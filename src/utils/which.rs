use std::borrow::Cow;
use std::env;
use std::ffi::{OsStr, OsString};
use std::io;
use std::path::{Component, Path, PathBuf};
use std::sync::OnceLock;

use which::WhichConfig;
use which::sys::{RealSys, Sys};

use crate::utils::PathExt;

/// `which::sys::Sys` wrapper that restricts Windows `PATHEXT` lookups to
/// extensions that `std::process::Command` can actually execute (`.EXE`,
/// `.COM`, `.BAT`, `.CMD`), avoiding wasted filesystem probes for `.VBS`,
/// `.JS`, `.WSF`, `.MSC`, `.PS1`, etc.
struct ExecutableSys;

impl Sys for ExecutableSys {
    type ReadDirEntry = <RealSys as Sys>::ReadDirEntry;
    type Metadata = <RealSys as Sys>::Metadata;

    #[inline]
    fn is_windows(&self) -> bool {
        RealSys.is_windows()
    }

    #[inline]
    fn current_dir(&self) -> io::Result<PathBuf> {
        RealSys.current_dir()
    }

    #[inline]
    fn home_dir(&self) -> Option<PathBuf> {
        RealSys.home_dir()
    }

    #[inline]
    fn env_split_paths(&self, paths: &OsStr) -> Vec<PathBuf> {
        RealSys.env_split_paths(paths)
    }

    #[inline]
    fn env_path(&self) -> Option<OsString> {
        RealSys.env_path()
    }

    #[inline]
    fn env_path_ext(&self) -> Option<OsString> {
        RealSys.env_path_ext()
    }

    fn env_windows_path_ext(&self) -> Cow<'static, [String]> {
        static PATH_EXTENSIONS: OnceLock<Vec<String>> = OnceLock::new();
        let exts = PATH_EXTENSIONS
            .get_or_init(|| filter_command_path_ext(RealSys.env_windows_path_ext().as_ref()));
        Cow::Borrowed(exts)
    }

    #[inline]
    fn metadata(&self, path: &Path) -> io::Result<Self::Metadata> {
        RealSys.metadata(path)
    }

    #[inline]
    fn symlink_metadata(&self, path: &Path) -> io::Result<Self::Metadata> {
        RealSys.symlink_metadata(path)
    }

    #[inline]
    fn read_dir(
        &self,
        path: &Path,
    ) -> io::Result<Box<dyn Iterator<Item = io::Result<Self::ReadDirEntry>>>> {
        RealSys.read_dir(path)
    }

    #[inline]
    fn is_valid_executable(&self, path: &Path) -> io::Result<bool> {
        RealSys.is_valid_executable(path)
    }
}

/// Filter `PATHEXT` entries to extensions that `std::process::Command` can execute
/// on Windows, preserving the user's configured priority order.
fn filter_command_path_ext(exts: &[String]) -> Vec<String> {
    exts.iter()
        .filter(|ext| {
            [".EXE", ".COM", ".BAT", ".CMD"]
                .iter()
                .any(|allowed| ext.eq_ignore_ascii_case(allowed))
        })
        .cloned()
        .collect()
}

/// A wrapper around `which::which` that limits Windows `PATHEXT` probes to
/// `Command`-executable extensions and resolves Scoop shim executables to
/// their actual target executables, avoiding the overhead of launching the
/// shim process.
pub fn which<T: AsRef<OsStr>>(binary_name: T) -> Result<PathBuf, which::Error> {
    WhichConfig::new_with_sys(ExecutableSys)
        .binary_name(binary_name.as_ref().to_os_string())
        .first_result()
        .map(resolve_scoop_shim)
}

/// Resolve a Scoop shim executable to its target executable.
///
/// The path is returned unchanged unless it is an absolute `.exe` inside a
/// Scoop `shims` directory whose adjacent `.shim` file points to an existing
/// `.exe`/`.com` target and forwards no extra arguments or other directives
/// (a shim with `args`, `cwd`, etc. has to run as-is).
pub fn resolve_scoop_shim(path: PathBuf) -> PathBuf {
    if let Some(resolved) = resolve_scoop_shim_with(&path, scoop_roots) {
        log::trace!("Resolved Scoop shim executable {path:?} to target {resolved:?}");
        resolved
    } else {
        log::trace!("No Scoop shim resolution for {path:?}");
        path
    }
}

/// Resolve a Scoop shim executable to its target executable, if applicable.
fn resolve_scoop_shim_with(
    path: &Path,
    scoop_roots: impl FnOnce() -> Vec<PathBuf>,
) -> Option<PathBuf> {
    if !path.is_absolute()
        || !path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"))
    {
        return None;
    }

    let parent = path.parent()?;
    if parent
        .file_name()
        .is_none_or(|name| !name.eq_ignore_ascii_case("shims"))
    {
        return None;
    }

    let potential_root = parent.parent()?;
    if !scoop_roots()
        .iter()
        .any(|root| root.normalised_equals_ignore_ascii_case(potential_root))
    {
        return None;
    }

    parse_shim_file(&path.with_extension("shim"))
        // Avoid canonicalize here so Scoop's `current` junction is preserved.
        .filter(|target| has_direct_executable_extension(target) && target.is_file())
}

/// Retrieve the possible Scoop root directories on the system.
fn scoop_roots() -> Vec<PathBuf> {
    scoop_roots_from(|name| env::var_os(name))
}

fn scoop_roots_from(var_os: impl Fn(&str) -> Option<OsString>) -> Vec<PathBuf> {
    let absolute = |name| var_os(name).map(PathBuf::from).filter(|p| p.is_absolute());
    [("SCOOP", "USERPROFILE"), ("SCOOP_GLOBAL", "ProgramData")]
        .into_iter()
        .filter_map(|(var, default_base)| {
            absolute(var).or_else(|| absolute(default_base).map(|base| base.join("scoop")))
        })
        .collect()
}

/// Check whether `target` can be executed directly via `CreateProcessW` without
/// needing a shell or the Scoop shim wrapper (which may handle `.ps1`, `.bat`,
/// `.cmd`, `.py`, `.jar`, etc.).
fn has_direct_executable_extension(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("exe") || ext.eq_ignore_ascii_case("com"))
}

/// Parse a Scoop `.shim` file and return the target path.
///
/// Returns `None` if the shim forwards extra arguments, contains duplicate
/// `path` entries, or contains any other unsupported directives.
fn parse_shim_file(shim_path: &Path) -> Option<PathBuf> {
    let content = crate::utils::read_file(shim_path).ok()?;
    let content = content.strip_prefix('\u{feff}').unwrap_or(&content);
    let mut target_path = None;

    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        let (key, val) = line.split_once('=')?;
        let key = key.trim();
        if !key.eq_ignore_ascii_case("path") || target_path.is_some() {
            return None;
        }

        let val = val.trim();
        let val = if let Some(inner) = val.strip_prefix('"').and_then(|v| v.strip_suffix('"')) {
            inner.trim()
        } else {
            val
        };
        if val.is_empty() || val.contains('"') {
            return None;
        }

        target_path = Some(PathBuf::from(val));
    }

    let target_path = target_path?;
    if target_path.is_absolute() {
        std::path::absolute(&target_path).ok()
    } else if !matches!(
        target_path.components().next(),
        Some(Component::Prefix(_) | Component::RootDir)
    ) {
        let parent = shim_path.parent()?;
        std::path::absolute(parent.join(target_path)).ok()
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use crate::utils;

    use super::*;
    use std::fs;
    use tempfile::tempdir;

    fn write_shim(dir: &Path, name: &str, content: &str) -> PathBuf {
        let shim_exe = dir.join(name).with_extension("exe");
        utils::write_file(&shim_exe, "").unwrap();
        let shim_config = dir.join(name).with_extension("shim");
        utils::write_file(&shim_config, content).unwrap();
        shim_exe
    }

    #[test]
    fn test_parse_shim_file_simple_path() -> std::io::Result<()> {
        let dir = tempdir()?;
        let shim_path = dir.path().join("test.shim");
        fs::write(
            &shim_path,
            "path = C:\\scoop\\apps\\git\\current\\bin\\git.exe\n",
        )?;
        assert_eq!(
            parse_shim_file(&shim_path),
            Some(PathBuf::from("C:\\scoop\\apps\\git\\current\\bin\\git.exe"))
        );
        dir.close()
    }

    #[test]
    fn test_parse_shim_file_utf8_bom_and_crlf() -> std::io::Result<()> {
        let dir = tempdir()?;
        let shim_path = dir.path().join("test.shim");
        fs::write(
            &shim_path,
            "\u{feff}path = \"C:\\scoop\\apps\\git\\current\\bin\\git.exe\"\r\n",
        )?;
        assert_eq!(
            parse_shim_file(&shim_path),
            Some(PathBuf::from("C:\\scoop\\apps\\git\\current\\bin\\git.exe"))
        );
        dir.close()
    }

    #[test]
    fn test_parse_shim_file_quotes() -> std::io::Result<()> {
        let dir = tempdir()?;
        let shim_path = dir.path().join("test.shim");
        fs::write(
            &shim_path,
            "path = \"C:\\scoop\\apps\\git\\current\\bin\\git.exe\"\n",
        )?;
        assert_eq!(
            parse_shim_file(&shim_path),
            Some(PathBuf::from("C:\\scoop\\apps\\git\\current\\bin\\git.exe"))
        );

        // Paths containing single quotes are valid on Windows and must not be mangled.
        fs::write(
            &shim_path,
            "path = C:\\Users\\O'Brien\\scoop\\apps\\git\\current\\bin\\git.exe\n",
        )?;
        assert_eq!(
            parse_shim_file(&shim_path),
            Some(PathBuf::from(
                "C:\\Users\\O'Brien\\scoop\\apps\\git\\current\\bin\\git.exe"
            ))
        );

        // Malformed or empty quoted values must be rejected.
        for invalid in [
            "path = \"\"\n",
            "path = \"   \"\n",
            "path = \"C:\\scoop\\git.exe\n",
            "path = \"C:\\scoop\\git.exe\" trailing\n",
            "path = \"C:\\scoop\"\\git.exe\"\n",
        ] {
            fs::write(&shim_path, invalid)?;
            assert_eq!(
                parse_shim_file(&shim_path),
                None,
                "invalid shim line should be rejected: {invalid:?}"
            );
        }
        dir.close()
    }

    #[test]
    fn test_parse_shim_file_duplicate_path() -> std::io::Result<()> {
        let dir = tempdir()?;
        let shim_path = dir.path().join("test.shim");
        fs::write(
            &shim_path,
            "path = C:\\scoop\\apps\\git\\a\\git.exe\npath = C:\\scoop\\apps\\git\\b\\git.exe\n",
        )?;
        assert_eq!(parse_shim_file(&shim_path), None);
        dir.close()
    }

    #[test]
    fn test_parse_shim_file_drive_relative_and_rooted() -> std::io::Result<()> {
        let dir = tempdir()?;
        let shim_path = dir.path().join("test.shim");
        for invalid in [
            "path = C:relative\\git.exe\n",
            "path = \\rooted\\git.exe\n",
            "path = /rooted/git.exe\n",
        ] {
            fs::write(&shim_path, invalid)?;
            assert_eq!(
                parse_shim_file(&shim_path),
                None,
                "ambiguous Windows path should be rejected: {invalid:?}"
            );
        }
        dir.close()
    }

    #[test]
    fn test_parse_shim_file_non_empty_args() -> std::io::Result<()> {
        let dir = tempdir()?;
        let shim_path = dir.path().join("test.shim");
        fs::write(
            &shim_path,
            "path = C:\\scoop\\apps\\git\\current\\bin\\git.exe\nargs = --version\n",
        )?;
        assert_eq!(parse_shim_file(&shim_path), None);
        dir.close()
    }

    #[test]
    fn test_parse_shim_file_other_directives() -> std::io::Result<()> {
        let dir = tempdir()?;
        let shim_path = dir.path().join("test.shim");
        for directive in [
            "args = ",
            "args = \"\"",
            "cwd = C:\\somewhere",
            "workingdir = C:\\somewhere",
        ] {
            fs::write(
                &shim_path,
                format!("path = C:\\scoop\\apps\\git\\current\\bin\\git.exe\n{directive}\n"),
            )?;
            assert_eq!(parse_shim_file(&shim_path), None);
        }
        dir.close()
    }

    #[test]
    fn test_parse_shim_file_comments_and_spaces() -> std::io::Result<()> {
        let dir = tempdir()?;
        let shim_path = dir.path().join("test.shim");
        fs::write(
            &shim_path,
            "# This is a comment\n  ; Another comment\npath   =   C:\\test.exe  \n",
        )?;
        assert_eq!(
            parse_shim_file(&shim_path),
            Some(PathBuf::from("C:\\test.exe"))
        );
        dir.close()
    }

    #[test]
    fn test_resolve_scoop_shim() -> std::io::Result<()> {
        let dir = tempdir()?;

        // Mock a Scoop-like directory structure:
        // dir/
        //   SHIMS/
        //     git.exe (empty placeholder)
        //     git.shim (path = ../apps/git/git.exe)
        //   apps/
        //     git/
        //       git.exe (empty placeholder)
        let root_dir = dir.path();
        let shims_dir = root_dir.join("SHIMS");
        let apps_dir = root_dir.join("apps").join("git");
        fs::create_dir_all(&shims_dir)?;
        fs::create_dir_all(&apps_dir)?;

        let shim_exe = write_shim(&shims_dir, "git", "path = ../apps/git/git.exe\n");
        let target_exe = apps_dir.join("git.exe");
        utils::write_file(&target_exe, "")?;

        // Test case-insensitive root matching (e.g. different casing between PATH and SCOOP).
        let upper_root = PathBuf::from(root_dir.to_string_lossy().to_uppercase());
        let resolved = resolve_scoop_shim_with(&shim_exe, || vec![upper_root.clone()])
            .expect("The shim should resolve to the target executable");
        assert!(
            !resolved.components().any(|c| c == Component::ParentDir),
            "The resolved path ({resolved:?}) should have `..` normalized"
        );
        assert_eq!(
            dunce::canonicalize(&resolved)?,
            dunce::canonicalize(&target_exe)?,
            "The resolved path ({resolved:?}) should match the target executable ({target_exe:?})"
        );

        // Non-shim executables should short-circuit before querying scoop_roots.
        assert_eq!(
            resolve_scoop_shim_with(&target_exe, || panic!("scoop_roots should not be called")),
            None,
            "A non-shim executable should not be resolved"
        );

        // A `shims` directory outside configured Scoop roots should not be resolved.
        assert_eq!(
            resolve_scoop_shim_with(&shim_exe, || vec![PathBuf::from("C:\\other\\scoop")]),
            None,
            "A shim outside configured Scoop roots should not be resolved"
        );
        dir.close()
    }

    #[test]
    fn test_scoop_roots_from() {
        let roots = scoop_roots_from(|name| match name {
            "SCOOP" => Some(OsString::from("relative\\scoop")),
            "USERPROFILE" => Some(OsString::from("C:\\Users\\test")),
            "SCOOP_GLOBAL" => Some(OsString::from("D:\\GlobalScoop")),
            "ProgramData" => Some(OsString::from("C:\\ProgramData")),
            _ => None,
        });
        assert_eq!(
            roots,
            vec![
                PathBuf::from("C:\\Users\\test\\scoop"),
                PathBuf::from("D:\\GlobalScoop"),
            ]
        );
    }

    #[test]
    fn test_resolve_scoop_shim_rejects_non_direct_executable_targets() -> std::io::Result<()> {
        let dir = tempdir()?;
        let root_dir = dir.path();
        let shims_dir = root_dir.join("shims");
        let apps_dir = root_dir.join("apps").join("tool");
        fs::create_dir_all(&shims_dir)?;
        fs::create_dir_all(&apps_dir)?;

        for ext in ["ps1", "cmd", "bat", "py", "jar", "vbs"] {
            let target = apps_dir.join(format!("tool.{ext}"));
            utils::write_file(&target, "")?;
            let shim_exe = write_shim(
                &shims_dir,
                "tool",
                &format!("path = ../apps/tool/tool.{ext}\n"),
            );
            assert_eq!(
                resolve_scoop_shim_with(&shim_exe, || vec![root_dir.to_path_buf()]),
                None,
                "Non-Win32-executable target .{ext} should not bypass the shim"
            );
        }

        // `.com` executables can be launched directly via CreateProcessW.
        let com_target = apps_dir.join("tool.com");
        utils::write_file(&com_target, "")?;
        let shim_exe = write_shim(&shims_dir, "tool", "path = ../apps/tool/tool.com\n");
        assert!(
            resolve_scoop_shim_with(&shim_exe, || vec![root_dir.to_path_buf()]).is_some(),
            ".com target should resolve"
        );

        dir.close()
    }

    #[test]
    fn test_resolve_scoop_shim_with_args() -> std::io::Result<()> {
        let dir = tempdir()?;
        let root_dir = dir.path();
        let shims_dir = root_dir.join("shims");
        fs::create_dir_all(&shims_dir)?;

        let shim_exe = write_shim(
            &shims_dir,
            "git",
            "path = ../apps/git/git.exe\nargs = status\n",
        );

        assert_eq!(
            resolve_scoop_shim_with(&shim_exe, || vec![root_dir.to_path_buf()]),
            None,
            "The shim forwards extra arguments, so it is not resolved to the target"
        );
        dir.close()
    }

    #[test]
    fn test_resolve_scoop_shim_missing_target() -> std::io::Result<()> {
        let dir = tempdir()?;
        let root_dir = dir.path();
        let shims_dir = root_dir.join("shims");
        fs::create_dir_all(&shims_dir)?;

        let shim_exe = write_shim(&shims_dir, "git", "path = ../apps/git/git.exe\n");

        assert_eq!(
            resolve_scoop_shim_with(&shim_exe, || vec![root_dir.to_path_buf()]),
            None,
            "The shim target does not exist, so it is not resolved to the target"
        );
        dir.close()
    }

    #[test]
    fn test_resolve_scoop_shim_requires_absolute_path() {
        assert_eq!(
            resolve_scoop_shim_with(Path::new("shims\\git.exe"), || {
                panic!("scoop_roots should not be called")
            }),
            None
        );
    }

    #[test]
    fn test_filter_command_path_ext() {
        let input: Vec<String> = [
            ".COM", ".EXE", ".BAT", ".CMD", ".VBS", ".VBE", ".JS", ".JSE", ".WSF", ".WSH", ".MSC",
            ".PY", ".PS1",
        ]
        .into_iter()
        .map(String::from)
        .collect();

        assert_eq!(
            filter_command_path_ext(&input),
            vec![".COM", ".EXE", ".BAT", ".CMD"]
        );
    }

    #[test]
    fn test_executable_sys_skips_non_command_extensions() -> std::io::Result<()> {
        let dir = tempdir()?;
        let vbs = dir.path().join("onlyscript.vbs");
        let cmd = dir.path().join("batchtool.cmd");
        utils::write_file(&vbs, "")?;
        utils::write_file(&cmd, "")?;

        let vbs_res = WhichConfig::new_with_sys(ExecutableSys)
            .binary_name("onlyscript".into())
            .custom_path_list(dir.path().as_os_str().to_os_string())
            .first_result();
        assert!(vbs_res.is_err(), ".vbs should not be returned by which");

        let cmd_res = WhichConfig::new_with_sys(ExecutableSys)
            .binary_name("batchtool".into())
            .custom_path_list(dir.path().as_os_str().to_os_string())
            .first_result();
        assert_eq!(cmd_res.ok(), Some(cmd));

        dir.close()
    }
}
