use crate::utils::{self, escape::visible_controls};
use log::{Level, Metadata, Record};
use nu_ansi_term::Color;
use std::sync::OnceLock;
use std::{
    collections::HashSet,
    env,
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

/// Returns the path to the log directory.
pub fn get_log_dir() -> PathBuf {
    env::var_os("STARSHIP_CACHE").map_or_else(
        || {
            utils::home_dir()
                .map(|home| home.join(".cache"))
                .or_else(dirs::cache_dir)
                .unwrap_or_else(std::env::temp_dir)
                .join("starship")
        },
        PathBuf::from,
    )
}

/// Deletes all log files in the log directory that were modified more than 24 hours ago.
pub fn cleanup_log_files<P: AsRef<Path>>(path: P) {
    let log_dir = path.as_ref();
    let Ok(log_files) = fs::read_dir(log_dir) else {
        // Avoid noisily handling errors in this cleanup function.
        return;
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
            let _ = fs::remove_file(file.path());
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
        let log_dir = get_log_dir();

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
}
