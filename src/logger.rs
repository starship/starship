use crate::utils::{self, escape::visible_controls};
use log::{Level, Metadata, Record};
use nu_ansi_term::Color;
use std::sync::OnceLock;
use std::{
    collections::HashSet,
    env,
    ffi::OsString,
    fs::{self, File, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    sync::{Mutex, RwLock},
};

pub struct StarshipLogger {
    log_file: OnceLock<Result<Mutex<File>, std::io::Error>>,
    log_file_path: PathBuf,
    log_file_content: OnceLock<RwLock<HashSet<String>>>,
    log_level: Level,
}

fn log_level_from_env() -> Level {
    env::var("STARSHIP_LOG").map_or(Level::Warn, |level| {
        match level.to_ascii_lowercase().as_str() {
            "trace" => Level::Trace,
            "debug" => Level::Debug,
            "info" => Level::Info,
            "warn" => Level::Warn,
            "error" => Level::Error,
            _ => Level::Warn,
        }
    })
}

struct LazyLogger {
    log_level: Level,
    logger: OnceLock<StarshipLogger>,
}

impl LazyLogger {
    const fn new(log_level: Level) -> Self {
        Self {
            log_level,
            logger: OnceLock::new(),
        }
    }
}

impl log::Log for LazyLogger {
    fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.level() <= self.log_level
    }

    fn log(&self, record: &Record) {
        if !self.enabled(record.metadata()) {
            return;
        }
        self.logger
            .get_or_init(|| StarshipLogger::with_level(self.log_level))
            .log(record);
    }

    fn flush(&self) {
        if let Some(logger) = self.logger.get() {
            logger.flush();
        }
    }
}

fn get_cache_dir_with(
    starship_cache: Option<OsString>,
    xdg_cache_home: Option<OsString>,
    home_dir: Option<PathBuf>,
) -> PathBuf {
    if let Some(cache_dir) = starship_cache.filter(|val| !val.is_empty()) {
        return PathBuf::from(cache_dir);
    }

    // The usual XDG parser logs relative paths, including during logger initialization.
    xdg_cache_home
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| home_dir.map(|home| home.join(".cache")))
        .or_else(dirs::cache_dir)
        .unwrap_or_else(std::env::temp_dir)
        .join("starship")
}

fn get_legacy_cache_dir_with(
    starship_cache: Option<OsString>,
    home_dir: Option<PathBuf>,
) -> Option<PathBuf> {
    if starship_cache.is_some_and(|val| !val.is_empty()) {
        return None;
    }

    home_dir.map(|home| home.join(".cache").join("starship"))
}

/// Returns the path to the cache/log directory.
pub fn get_cache_dir() -> PathBuf {
    get_cache_dir_with(
        env::var_os("STARSHIP_CACHE"),
        env::var_os("XDG_CACHE_HOME"),
        utils::home_dir(),
    )
}

/// Deletes all log files in the given directory that were modified more than 24 hours ago.
/// Returns `true` if the directory was readable.
fn cleanup_log_files_inner(log_dir: &Path) -> bool {
    let Ok(log_files) = fs::read_dir(log_dir) else {
        // Avoid noisily handling errors in this cleanup function.
        return false;
    };

    for file in log_files {
        // Skip files that can't be read.
        let Ok(file) = file else {
            continue;
        };

        // Avoid deleting files that don't look like log files.
        if !file
            .path()
            .file_name()
            .unwrap_or_default()
            .to_str()
            .unwrap_or_default()
            .starts_with("session_")
            || file.path().extension() != Some("log".as_ref())
        {
            continue;
        }

        // Read metadata to check file age.
        let Ok(metadata) = file.metadata() else {
            continue;
        };

        // Avoid handling anything that isn't a file.
        if !metadata.is_file() {
            continue;
        }

        // Get the file's modification time.
        let Ok(modified) = metadata.modified() else {
            continue;
        };

        // Delete the file if it hasn't changed in 24 hours.
        if modified.elapsed().unwrap_or_default().as_secs() > 60 * 60 * 24 {
            match fs::remove_file(file.path()) {
                Ok(()) => log::trace!("Removed expired log file {:?}", file.path()),
                Err(err) => {
                    log::debug!("Failed to remove expired log file {:?}: {err}", file.path());
                }
            }
        }
    }

    true
}

/// Deletes all log files in the log directory that were modified more than 24 hours ago.
pub fn cleanup_log_files<P: AsRef<Path>>(path: P) {
    cleanup_log_files_inner(path.as_ref());
}

/// Deletes expired log files in the active cache directory and, when distinct,
/// cleans the legacy `~/.cache/starship` directory and removes it if empty.
pub fn cleanup_log_dirs() {
    let starship_cache = env::var_os("STARSHIP_CACHE");
    let home_dir = utils::home_dir();
    let new_dir = get_cache_dir_with(
        starship_cache.clone(),
        env::var_os("XDG_CACHE_HOME"),
        home_dir.clone(),
    );
    let legacy_dir = get_legacy_cache_dir_with(starship_cache, home_dir);
    cleanup_log_dirs_in(&new_dir, legacy_dir.as_deref());
}

fn cleanup_log_dirs_in(new_dir: &Path, legacy_dir: Option<&Path>) {
    log::debug!("Cleaning expired log files in cache dir {new_dir:?}");
    cleanup_log_files_inner(new_dir);

    if let Some(old_dir) = legacy_dir
        && old_dir != new_dir
        && !same_file::is_same_file(new_dir, old_dir).unwrap_or(false)
    {
        log::debug!("Checking legacy cache dir {old_dir:?} for expired log files");
        if cleanup_log_files_inner(old_dir) {
            match fs::remove_dir(old_dir) {
                Ok(()) => log::debug!("Removed empty legacy cache dir {old_dir:?}"),
                Err(err) => log::debug!("Did not remove legacy cache dir {old_dir:?}: {err}"),
            }
        }
    }
}

impl Default for StarshipLogger {
    fn default() -> Self {
        Self::with_level(log_level_from_env())
    }
}

impl StarshipLogger {
    fn with_level(log_level: Level) -> Self {
        let log_dir = get_cache_dir();

        if let Err(err) = fs::create_dir_all(&log_dir) {
            eprintln!("Unable to create log dir {log_dir:?}: {err:?}!");
        }
        let session_log_file = log_dir.join(format!(
            "session_{}.log",
            env::var("STARSHIP_SESSION_KEY").unwrap_or_default()
        ));

        Self {
            log_file_content: OnceLock::new(),
            log_file: OnceLock::new(),
            log_file_path: session_log_file,
            log_level,
        }
    }

    /// Override the minimum log level
    pub const fn set_log_level(&mut self, level: log::Level) {
        self.log_level = level;
    }

    /// Override the log level path
    /// This won't change anything if a log file was already opened
    pub fn set_log_file_path(&mut self, path: PathBuf) {
        self.log_file_content.take();
        self.log_file_path = path;
    }
}

impl log::Log for StarshipLogger {
    fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.level() <= self.log_level
    }

    fn log(&self, record: &Record) {
        // Early return if the log level is not enabled
        if !self.enabled(record.metadata()) {
            return;
        }

        // A message may quote a file, a path or the output of a command, and
        // both a terminal and whoever reads the log file must see it as text.
        let message = visible_controls(record.args().to_string());
        let to_print = format!(
            "[{}] - ({}): {message}",
            record.level(),
            record.module_path().unwrap_or_default(),
        );

        // Only warnings and errors need deduplication. Reading the session file
        // can emit trace and debug records, which must bypass this OnceLock.
        if record.level() <= Level::Warn {
            let contents = self.log_file_content.get_or_init(|| {
                let previous = utils::read_file(&self.log_file_path).unwrap_or_default();
                RwLock::new(previous.lines().map(str::to_owned).collect())
            });
            if contents.read().is_ok_and(|c| c.contains(&to_print)) {
                return;
            }

            let log_file = match self.log_file.get_or_init(|| {
                OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(&self.log_file_path)
                    .map(Mutex::new)
            }) {
                Ok(log_file) => log_file,
                Err(err) => {
                    eprintln!(
                        "Unable to open session log file {:?}: {err:?}!",
                        self.log_file_path
                    );
                    return;
                }
            };

            let mut file_handle = match log_file.lock() {
                Ok(file_handle) => file_handle,
                Err(err) => {
                    eprintln!("Log file writer mutex was poisoned! {err:?}");
                    return;
                }
            };
            if let Err(err) = writeln!(file_handle, "{to_print}") {
                eprintln!("Unable to write to session log file {err:?}!");
            }
            if let Ok(mut c) = contents.write() {
                c.insert(to_print);
            }
        }

        // Print messages to stderr
        eprintln!(
            "[{}] - ({}): {message}",
            match record.level() {
                Level::Trace => Color::Blue.dimmed().paint(format!("{}", record.level())),
                Level::Debug => Color::Cyan.paint(format!("{}", record.level())),
                Level::Info => Color::White.paint(format!("{}", record.level())),
                Level::Warn => Color::Yellow.paint(format!("{}", record.level())),
                Level::Error => Color::Red.paint(format!("{}", record.level())),
            },
            record.module_path().unwrap_or_default(),
        );
    }

    fn flush(&self) {
        if let Some(Ok(m)) = self.log_file.get() {
            let result = match m.lock() {
                Ok(mut file) => file.flush(),
                Err(err) => return eprintln!("Log file writer mutex was poisoned: {err:?}"),
            };
            if let Err(err) = result {
                eprintln!("Unable to flush the log file: {err:?}");
            }
        }
    }
}

pub fn init() {
    let log_level = log_level_from_env();
    log::set_boxed_logger(Box::new(LazyLogger::new(log_level))).unwrap();
    log::set_max_level(log_level.to_level_filter());
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::utils::read_file;
    use log::Log;
    use std::fs::{File, FileTimes};
    use std::io;
    use std::time::SystemTime;

    #[test]
    fn lazy_logger_skips_disabled_records_without_initializing() {
        let logger = LazyLogger::new(Level::Warn);
        let record = Record::builder()
            .level(Level::Debug)
            .args(format_args!("debug"))
            .build();
        logger.log(&record);
        assert!(logger.logger.get().is_none());
    }

    #[test]
    fn test_log_to_file() -> io::Result<()> {
        let log_dir = tempfile::tempdir()?;
        let log_file = log_dir.path().join("test.log");

        let mut logger = StarshipLogger::default();
        logger.set_log_file_path(log_file.clone());
        logger.set_log_level(Level::Warn);

        // Load at all log levels
        logger.log(
            &Record::builder()
                .level(Level::Error)
                .args(format_args!("error"))
                .build(),
        );
        logger.log(
            &Record::builder()
                .level(Level::Warn)
                .args(format_args!("warn"))
                .build(),
        );
        logger.log(
            &Record::builder()
                .level(Level::Info)
                .args(format_args!("info"))
                .build(),
        );
        logger.log(
            &Record::builder()
                .level(Level::Debug)
                .args(format_args!("debug"))
                .build(),
        );
        logger.log(
            &Record::builder()
                .level(Level::Trace)
                .args(format_args!("trace"))
                .build(),
        );

        // Print duplicate messages
        logger.log(
            &Record::builder()
                .level(Level::Warn)
                .args(format_args!("warn"))
                .build(),
        );
        logger.log(
            &Record::builder()
                .level(Level::Error)
                .args(format_args!("error"))
                .build(),
        );

        logger.flush();
        drop(logger);

        let content = read_file(log_file)?;

        assert_eq!(content, "[ERROR] - (): error\n[WARN] - (): warn\n");

        log_dir.close()
    }

    #[test]
    fn a_logged_control_sequence_is_written_as_text() -> io::Result<()> {
        let log_dir = tempfile::tempdir()?;
        let log_file = log_dir.path().join("test.log");

        let mut logger = StarshipLogger::default();
        logger.set_log_file_path(log_file.clone());
        logger.set_log_level(Level::Warn);
        logger.log(
            &Record::builder()
                .level(Level::Warn)
                .args(format_args!(
                    "</b\x1b]52;c;SGk=\x07>\n\tat \u{9b}2Jline 1\r\x7f"
                ))
                .build(),
        );
        logger.flush();
        drop(logger);

        assert_eq!(
            read_file(log_file)?,
            "[WARN] - (): </b^[]52;c;SGk=^G>\n\tat \\u{9b}2Jline 1^M^?\n"
        );

        log_dir.close()
    }

    #[test]
    fn test_dedup_from_file() -> io::Result<()> {
        let log_dir = tempfile::tempdir()?;
        let log_file = log_dir.path().join("test.log");
        {
            let mut file = File::create(&log_file)?;
            file.write_all(b"[WARN] - (): warn\n")?;
            file.sync_all()?;
        }

        let mut logger = StarshipLogger::default();
        logger.set_log_file_path(log_file.clone());
        logger.set_log_level(Level::Warn);

        // This message should not be printed or written to the log file
        logger.log(
            &Record::builder()
                .level(Level::Warn)
                .args(format_args!("warn"))
                .build(),
        );
        // This message should be printed and written to the log file
        logger.log(
            &Record::builder()
                .level(Level::Warn)
                .args(format_args!("warn2"))
                .build(),
        );

        logger.flush();
        drop(logger);

        let content = read_file(log_file)?;

        assert_eq!(content, "[WARN] - (): warn\n[WARN] - (): warn2\n");

        log_dir.close()
    }

    #[test]
    fn test_cleanup() -> io::Result<()> {
        let log_dir = tempfile::tempdir()?;

        // Should not be deleted
        let non_matching_file = log_dir.path().join("non-matching.log");
        let non_matching_file2 = log_dir.path().join("session_.exe");
        let new_file = log_dir.path().join("session_new.log");
        let directory = log_dir.path().join("session_dir.log");

        // Should be deleted
        let old_file = log_dir.path().join("session_old.log");

        for file in &[
            &non_matching_file,
            &non_matching_file2,
            &new_file,
            &old_file,
        ] {
            File::create(file)?;
        }
        fs::create_dir(&directory)?;

        let times = FileTimes::new()
            .set_accessed(SystemTime::UNIX_EPOCH)
            .set_modified(SystemTime::UNIX_EPOCH);

        // Set all files except the new file to be older than 24 hours
        for file in &[
            &non_matching_file,
            &non_matching_file2,
            &old_file,
            &directory,
        ] {
            let Ok(f) = File::open(file) else {
                panic!("Unable to open file {file:?}!")
            };

            match f.set_times(times) {
                Err(err) if err.kind() == io::ErrorKind::PermissionDenied => {
                    // Ignore permission errors (e.g. on Windows)
                    eprintln!("Unable to set file times for {file:?}: {err:?}");
                    return Ok(());
                }
                other => other,
            }?;
            f.sync_all()?;
        }

        cleanup_log_files(log_dir.path());

        for file in &[
            &non_matching_file,
            &non_matching_file2,
            &new_file,
            &directory,
        ] {
            assert!(file.exists(), "File {file:?} should exist");
        }

        assert!(!old_file.exists(), "File {old_file:?} should not exist");

        log_dir.close()
    }

    #[test]
    fn test_get_cache_dir_precedence() {
        let home = if cfg!(windows) {
            PathBuf::from(r"C:\test-home")
        } else {
            PathBuf::from("/test-home")
        };
        let xdg_cache = if cfg!(windows) {
            PathBuf::from(r"C:\xdg-cache")
        } else {
            PathBuf::from("/xdg-cache")
        };
        let explicit_cache = if cfg!(windows) {
            PathBuf::from(r"C:\explicit-cache")
        } else {
            PathBuf::from("/explicit-cache")
        };

        // STARSHIP_CACHE wins over XDG_CACHE_HOME and HOME
        assert_eq!(
            get_cache_dir_with(
                Some(explicit_cache.as_os_str().to_os_string()),
                Some(xdg_cache.as_os_str().to_os_string()),
                Some(home.clone()),
            ),
            explicit_cache
        );

        // XDG_CACHE_HOME wins over HOME/.cache
        assert_eq!(
            get_cache_dir_with(
                None,
                Some(xdg_cache.as_os_str().to_os_string()),
                Some(home.clone()),
            ),
            xdg_cache.join("starship")
        );

        // Relative or empty XDG_CACHE_HOME is ignored per XDG spec
        assert_eq!(
            get_cache_dir_with(
                None,
                Some(OsString::from("relative/cache")),
                Some(home.clone())
            ),
            home.join(".cache").join("starship")
        );
        assert_eq!(
            get_cache_dir_with(None, Some(OsString::new()), Some(home.clone())),
            home.join(".cache").join("starship")
        );

        // Legacy dir is suppressed when STARSHIP_CACHE is set
        assert_eq!(
            get_legacy_cache_dir_with(
                Some(explicit_cache.as_os_str().to_os_string()),
                Some(home.clone()),
            ),
            None
        );
        assert_eq!(
            get_legacy_cache_dir_with(None, Some(home.clone())),
            Some(home.join(".cache").join("starship"))
        );
    }

    #[test]
    fn test_cleanup_log_dirs_removes_empty_legacy_dir_and_preserves_other_files() -> io::Result<()>
    {
        let root = tempfile::tempdir()?;
        let new_dir = root.path().join("xdg_cache").join("starship");
        let old_dir = root.path().join("legacy_cache").join("starship");
        fs::create_dir_all(&new_dir)?;
        fs::create_dir_all(&old_dir)?;

        let times = FileTimes::new()
            .set_accessed(SystemTime::UNIX_EPOCH)
            .set_modified(SystemTime::UNIX_EPOCH);

        let new_expired = new_dir.join("session_expired.log");
        let old_expired = old_dir.join("session_expired.log");
        let other_file = old_dir.join("keep_me.txt");

        for path in [&new_expired, &old_expired, &other_file] {
            let f = File::create(path)?;
            match f.set_times(times) {
                Err(err) if err.kind() == io::ErrorKind::PermissionDenied => return Ok(()),
                other => other,
            }?;
            f.sync_all()?;
        }

        // First run: both expired logs deleted, but old_dir stays because other_file is present
        cleanup_log_dirs_in(&new_dir, Some(&old_dir));
        assert!(!new_expired.exists());
        assert!(!old_expired.exists());
        assert!(other_file.exists(), "unrelated file must not be deleted");
        assert!(old_dir.exists(), "non-empty legacy dir must not be removed");
        assert!(new_dir.exists(), "active cache dir must not be removed");

        // Once unrelated file is gone, empty legacy dir is removed
        fs::remove_file(&other_file)?;
        cleanup_log_dirs_in(&new_dir, Some(&old_dir));
        assert!(!old_dir.exists(), "empty legacy dir should be removed");
        assert!(new_dir.exists(), "active cache dir must still exist");

        // When new_dir == old_dir, active dir must never be removed even if empty
        cleanup_log_dirs_in(&new_dir, Some(&new_dir));
        assert!(new_dir.exists(), "active cache dir must never be removed");

        root.close()
    }
}
