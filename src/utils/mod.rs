pub mod duration;
pub mod env;
pub mod escape;
pub mod path;
pub mod process;
pub mod serde;
pub mod statusline;
#[cfg(windows)]
mod which;

use process_control::{ChildExt, Control};
use std::ffi::OsStr;
use std::fmt::Debug;
use std::fs;
use std::io::{Error, ErrorKind, Read, Result, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use crate::context::Context;
use crate::context::Shell;

pub use self::path::PathExt;
#[cfg(windows)]
pub use self::which::which;
#[cfg(not(windows))]
pub use which::which;

/// Default timeout for command execution in milliseconds
pub const DEFAULT_COMMAND_TIMEOUT_MS: u64 = 500;

/// Create a `PathBuf` from an absolute path, where the root directory will be mocked in test
#[cfg(not(test))]
#[inline]
#[allow(dead_code)]
pub fn context_path<S: AsRef<OsStr> + ?Sized>(_context: &Context, s: &S) -> PathBuf {
    PathBuf::from(s)
}

/// Create a `PathBuf` from an absolute path, where the root directory will be mocked in test
#[cfg(test)]
#[allow(dead_code)]
pub fn context_path<S: AsRef<OsStr> + ?Sized>(context: &Context, s: &S) -> PathBuf {
    let requested_path = PathBuf::from(s);

    if requested_path.is_absolute() {
        let mut path = PathBuf::from(context.root_dir.path());
        path.extend(requested_path.components().skip(1));
        path
    } else {
        requested_path
    }
}

/// The largest file `read_file` is willing to read.
const MAX_FILE_SIZE: u64 = 100 * 1024 * 1024;

/// Return the string contents of a file
pub fn read_file<P: AsRef<Path> + Debug>(file_name: P) -> Result<String> {
    log::trace!("Trying to read from {file_name:?}");

    // `O_NONBLOCK` so that the open itself cannot hang
    let mut options = fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(nix::fcntl::OFlag::O_NONBLOCK.bits());
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(windows::Win32::Storage::FileSystem::FILE_FLAG_BACKUP_SEMANTICS.0);
    }
    let file = options.open(file_name.as_ref())?;

    let stat = file.metadata()?;
    if !stat.is_file() {
        return Err(Error::new(
            ErrorKind::InvalidData,
            format!("{file_name:?} is not a file"),
        ));
    }
    if stat.len() > MAX_FILE_SIZE {
        return Err(Error::new(
            ErrorKind::InvalidData,
            format!("{file_name:?} is too large"),
        ));
    }

    // Bound the read as well, so a file that grows once it is open, or one whose
    // reported size is wrong, still cannot be read without limit.
    let mut out = String::new();
    #[allow(clippy::disallowed_methods)]
    let result = file
        .take(MAX_FILE_SIZE + 1)
        .read_to_string(&mut out)
        .and_then(|read| {
            if read as u64 > MAX_FILE_SIZE {
                Err(Error::new(
                    ErrorKind::InvalidData,
                    format!("{file_name:?} is too large"),
                ))
            } else {
                Ok(())
            }
        });

    if result.is_err() {
        log::debug!("Error reading file: {result:?}");
    } else {
        log::trace!("File read successfully");
    }

    result.map(|()| out)
}

/// Write a string to a file
#[cfg(test)]
pub fn write_file<P: AsRef<Path>, S: AsRef<str>>(file_name: P, text: S) -> Result<()> {
    let file_name = file_name.as_ref();
    let text = text.as_ref();

    log::trace!("Trying to write {text:?} to {file_name:?}");
    let mut file = match std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(file_name)
    {
        Ok(file) => file,
        Err(err) => {
            log::warn!("Error creating file: {err:?}");
            return Err(err);
        }
    };

    match file.write_all(text.as_bytes()) {
        Ok(()) => {
            log::trace!("File {file_name:?} written successfully");
        }
        Err(err) => {
            log::warn!("Error writing to file: {err:?}");
            return Err(err);
        }
    }
    file.sync_all()
}

/// Write contents to a file by first writing to a temporary file
/// and then move it to the target location in place
/// Only overwrites existing files if `force` is true
pub fn write_file_atomic<P: AsRef<Path>, S: AsRef<str>>(
    target_path: P,
    text: S,
    force: bool,
) -> std::result::Result<(), String> {
    let target_path = target_path.as_ref();
    let text = text.as_ref();

    log::trace!("Trying to write {text:?} to {target_path:?}");

    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut builder = tempfile::Builder::new();

    // On Unix, the default permissions are too restrictive, so we need to relax them
    // This should be safe because we're creating a temporary file in the same directory
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        let permissions = target_path.metadata().as_ref().map_or_else(
            |_| {
                let all_read_write = 0o666;
                std::fs::Permissions::from_mode(all_read_write)
            },
            fs::Metadata::permissions,
        );

        builder.permissions(permissions);
    }

    let Some(parent_dir) = target_path.parent() else {
        return Err(format!(
            "Unable to determine parent directory of {target_path:?}"
        ));
    };

    let mut temp_file = builder
        .tempfile_in(parent_dir)
        .map_err(|e| format!("Error creating temporary file: {e}"))?;

    if let Err(err) = temp_file.write_all(text.as_bytes()) {
        return Err(format!("Error writing to temporary file: {err}"));
    }

    let result = if force {
        temp_file.persist(target_path)
    } else {
        temp_file.persist_noclobber(target_path)
    };

    result.map_err(|e| {
        if !force && e.error.kind() == ErrorKind::AlreadyExists {
            "Error saving file, use --force to overwrite existing configuration file".to_string()
        } else {
            format!("Error moving temporary file to target location: {e}")
        }
    })?;

    log::trace!("File {target_path:?} written successfully");

    Ok(())
}

/// Reads command output from stderr or stdout depending on to which stream program streamed it's output
pub fn get_command_string_output(command: CommandOutput) -> String {
    if command.stdout.is_empty() {
        command.stderr
    } else {
        command.stdout
    }
}

/// On Apple platforms a second child can inherit a pipe between its creation
/// and setting close-on-exec. Serialize just the spawn so a shell reading a
/// script from stdin can see EOF while other commands are still running.
pub fn spawn(command: &mut Command) -> Result<Child> {
    #[cfg(target_vendor = "apple")]
    static SPAWNING: std::sync::Mutex<()> = std::sync::Mutex::new(());
    #[cfg(target_vendor = "apple")]
    let _spawning = SPAWNING
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    #[allow(clippy::disallowed_methods)]
    command.spawn()
}

/// Attempt to resolve `binary_name` from and creates a new `Command` pointing at it
/// This allows executing cmd files on Windows and prevents running executable from cwd on Windows
/// This function also initializes std{err,out,in} to protect against processes changing the console mode
pub fn create_command<T: AsRef<OsStr>>(binary_name: T) -> Result<Command> {
    let binary_name = binary_name.as_ref();
    log::trace!("Creating Command for binary {binary_name:?}");

    let full_path = match which(binary_name) {
        Ok(full_path) => {
            log::trace!("Using {full_path:?} as {binary_name:?}");
            full_path
        }
        Err(error) => {
            log::trace!("Unable to find {binary_name:?} in PATH, {error:?}");
            return Err(Error::new(ErrorKind::NotFound, error));
        }
    };

    #[allow(clippy::disallowed_methods)]
    let mut cmd = Command::new(full_path);
    cmd.stderr(Stdio::piped())
        .stdout(Stdio::piped())
        .stdin(Stdio::null());

    Ok(cmd)
}

#[derive(Debug, Clone)]
pub struct CommandOutput {
    pub stdout: String,
    pub stderr: String,
}

impl PartialEq for CommandOutput {
    fn eq(&self, other: &Self) -> bool {
        self.stdout == other.stdout && self.stderr == other.stderr
    }
}

#[cfg(test)]
pub fn display_command<T: AsRef<OsStr> + Debug, U: AsRef<OsStr> + Debug>(
    cmd: T,
    args: &[U],
) -> String {
    std::iter::once(cmd.as_ref())
        .chain(args.iter().map(AsRef::as_ref))
        .map(|i| i.to_string_lossy().into_owned())
        .collect::<Vec<String>>()
        .join(" ")
}

/// Why a command did not produce any output
#[derive(Debug)]
pub enum CommandError {
    /// The program could not be resolved in `PATH`
    NotFound,
    /// Setting up, starting, or waiting for the command failed
    Io(Error),
    TimedOut,
    /// The command ran but was not successful
    Failed {
        code: Option<i64>,
        stdout: String,
        stderr: String,
    },
    /// The command was successful, but its output is not valid UTF-8
    Decode,
}

impl std::fmt::Display for CommandError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotFound => write!(f, "program not found"),
            Self::Io(error) => write!(f, "{error}"),
            Self::TimedOut => write!(f, "command timed out"),
            Self::Failed { code, stderr, .. } => {
                write!(f, "command failed with exit code {code:?}: {stderr}")
            }
            Self::Decode => write!(f, "command output is not valid UTF-8"),
        }
    }
}

impl std::error::Error for CommandError {}

/// Execute a command and return the output on stdout and stderr if successful
pub fn exec_cmd<T: AsRef<OsStr> + Debug, U: AsRef<OsStr> + Debug>(
    cmd: T,
    args: &[U],
    time_limit: Duration,
) -> Option<CommandOutput> {
    log::trace!("Executing command {cmd:?} with args {args:?}");
    #[cfg(test)]
    if let Some(o) = mock_cmd(&cmd, args) {
        return o;
    }
    internal_exec_cmd(cmd, args, time_limit)
}

#[cfg(test)]
pub fn mock_cmd<T: AsRef<OsStr> + Debug, U: AsRef<OsStr> + Debug>(
    cmd: T,
    args: &[U],
) -> Option<Option<CommandOutput>> {
    let command = display_command(&cmd, args);
    let out = match command.as_str() {
        "bun --version" => Some(CommandOutput {
            stdout: String::from("0.1.4\n"),
            stderr: String::default(),
        }),
        "buf --version" => Some(CommandOutput {
            stdout: String::from("1.0.0"),
            stderr: String::default(),
        }),
        "cc --version" => Some(CommandOutput {
            stdout: String::from(
                "\
FreeBSD clang version 11.0.1 (git@github.com:llvm/llvm-project.git llvmorg-11.0.1-0-g43ff75f2c3fe)
Target: x86_64-unknown-freebsd13.0
Thread model: posix
InstalledDir: /usr/bin",
            ),
            stderr: String::default(),
        }),
        "gcc --version" => Some(CommandOutput {
            stdout: String::from(
                "\
cc (Debian 10.2.1-6) 10.2.1 20210110
Copyright (C) 2020 Free Software Foundation, Inc.
This is free software; see the source for copying conditions.  There is NO
warranty; not even for MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.",
            ),
            stderr: String::default(),
        }),
        "clang --version" => Some(CommandOutput {
            stdout: String::from(
                "\
OpenBSD clang version 11.1.0
Target: amd64-unknown-openbsd7.0
Thread model: posix
InstalledDir: /usr/bin",
            ),
            stderr: String::default(),
        }),
        "c++ --version" => Some(CommandOutput {
            stdout: String::from(
                "\
c++ (GCC) 14.2.1 20240910
Copyright (C) 2024 Free Software Foundation, Inc.
This is free software; see the source for copying conditions.  There is NO
warranty; not even for MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.",
            ),
            stderr: String::default(),
        }),
        "g++ --version" => Some(CommandOutput {
            stdout: String::from(
                "\
g++ (GCC) 14.2.1 20240910
Copyright (C) 2024 Free Software Foundation, Inc.
This is free software; see the source for copying conditions.  There is NO
warranty; not even for MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.",
            ),
            stderr: String::default(),
        }),
        "clang++ --version" => Some(CommandOutput {
            stdout: String::from(
                "\
clang version 19.1.7
Target: x86_64-pc-linux-gnu
Thread model: posix
InstalledDir: /usr/bin",
            ),
            stderr: String::default(),
        }),
        "cobc -version" => Some(CommandOutput {
            stdout: String::from(
                "\
cobc (GnuCOBOL) 3.1.2.0
Copyright (C) 2020 Free Software Foundation, Inc.
License GPLv3+: GNU GPL version 3 or later <https://gnu.org/licenses/gpl.html>
This is free software; see the source for copying conditions.  There is NO
warranty; not even for MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.
Written by Keisuke Nishida, Roger While, Ron Norman, Simon Sobisch, Edward Hart
Built     Dec 24 2020 19:08:58
Packaged  Dec 23 2020 12:04:58 UTC
C version \"10.2.0\"",
            ),
            stderr: String::default(),
        }),
        "crystal --version" => Some(CommandOutput {
            stdout: String::from(
                "\
Crystal 0.35.1 (2020-06-19)

LLVM: 10.0.0
Default target: x86_64-apple-macosx\n",
            ),
            stderr: String::default(),
        }),
        "dart --version" => Some(CommandOutput {
            stdout: String::default(),
            stderr: String::from(
                "Dart VM version: 2.8.4 (stable) (Wed Jun 3 12:26:04 2020 +0200) on \"macos_x64\"",
            ),
        }),
        "deno -V" => Some(CommandOutput {
            stdout: String::from("deno 1.8.3\n"),
            stderr: String::default(),
        }),
        "dummy_command" => Some(CommandOutput {
            stdout: String::from("stdout ok!\n"),
            stderr: String::from("stderr ok!\n"),
        }),
        "elixir --short-version" => Some(CommandOutput {
            stdout: String::from("1.10\n"),
            stderr: String::default(),
        }),
        "elixir --version" => Some(CommandOutput {
            stdout: String::from(
                "\
Erlang/OTP 22 [erts-10.6.4] [source] [64-bit] [smp:8:8] [ds:8:8:10] [async-threads:1] [hipe]

Elixir 1.10 (compiled with Erlang/OTP 22)\n",
            ),
            stderr: String::default(),
        }),
        "elm --version" => Some(CommandOutput {
            stdout: String::from("0.19.1\n"),
            stderr: String::default(),
        }),
        "fennel --version" => Some(CommandOutput {
            stdout: String::from("Fennel 1.2.1 on PUC Lua 5.4\n"),
            stderr: String::default(),
        }),
        "fossil version --no-th-hook" => Some(CommandOutput {
            stdout: String::from("This is fossil version 2.28\n"),
            stderr: String::default(),
        }),
        "fossil branch current" | "fossil branch current --no-th-hook" => Some(CommandOutput {
            stdout: String::from("topic-branch"),
            stderr: String::default(),
        }),
        "fossil branch new topic-branch trunk" | "fossil update topic-branch" => {
            Some(CommandOutput {
                stdout: String::default(),
                stderr: String::default(),
            })
        }
        "fossil diff -i --numstat" | "fossil diff -i --numstat --no-th-hook" => {
            Some(CommandOutput {
                stdout: String::from(
                    "\
         3          2 README.md
         3          2 TOTAL over 1 changed files",
                ),
                stderr: String::default(),
            })
        }
        "gleam --version" => Some(CommandOutput {
            stdout: String::from("gleam 1.0.0\n"),
            stderr: String::default(),
        }),
        "go version" => Some(CommandOutput {
            stdout: String::from("go version go1.12.1 linux/amd64\n"),
            stderr: String::default(),
        }),
        "ghc --numeric-version" => Some(CommandOutput {
            stdout: String::from("9.2.1\n"),
            stderr: String::default(),
        }),
        "helm version --short" => Some(CommandOutput {
            stdout: String::from("v3.1.1+gafe7058\n"),
            stderr: String::default(),
        }),
        s if s.ends_with("java -version") => Some(CommandOutput {
            stdout: String::from(
                "openjdk version \"13.0.2\" 2020-01-14\nOpenJDK Runtime Environment (build 13.0.2+8)\nOpenJDK 64-Bit Server VM (build 13.0.2+8, mixed mode, sharing)",
            ),
            stderr: String::default(),
        }),
        "scala-cli version --scala" => Some(CommandOutput {
            stdout: String::from("3.4.1"),
            stderr: String::default(),
        }),
        "scalac -version" => Some(CommandOutput {
            stdout: String::from(
                "Scala compiler version 2.13.5 -- Copyright 2002-2020, LAMP/EPFL and Lightbend, Inc.",
            ),
            stderr: String::default(),
        }),
        "julia --version" => Some(CommandOutput {
            stdout: String::from("julia version 1.4.0\n"),
            stderr: String::default(),
        }),
        "kotlin -version" => Some(CommandOutput {
            stdout: String::from("Kotlin version 1.4.21-release-411 (JRE 14.0.1+7)\n"),
            stderr: String::default(),
        }),
        "kotlinc -version" => Some(CommandOutput {
            stdout: String::from("info: kotlinc-jvm 1.4.21 (JRE 14.0.1+7)\n"),
            stderr: String::default(),
        }),
        "lua -v" => Some(CommandOutput {
            stdout: String::from("Lua 5.4.0  Copyright (C) 1994-2020 Lua.org, PUC-Rio\n"),
            stderr: String::default(),
        }),
        "luajit -v" => Some(CommandOutput {
            stdout: String::from(
                "LuaJIT 2.0.5 -- Copyright (C) 2005-2017 Mike Pall. http://luajit.org/\n",
            ),
            stderr: String::default(),
        }),
        "mojo --version" => Some(CommandOutput {
            stdout: String::from("mojo 24.4.0 (2cb57382)\n"),
            stderr: String::default(),
        }),
        "nats context info --json" => Some(CommandOutput {
            stdout: String::from("{\"name\":\"localhost\",\"url\":\"nats://localhost:4222\"}"),
            stderr: String::default(),
        }),
        "nim --version" => Some(CommandOutput {
            stdout: String::from(
                "\
Nim Compiler Version 1.2.0 [Linux: amd64]
Compiled at 2020-04-03
Copyright (c) 2006-2020 by Andreas Rumpf
git hash: 7e83adff84be5d0c401a213eccb61e321a3fb1ff
active boot switches: -d:release\n",
            ),
            stderr: String::default(),
        }),
        "node --version" => Some(CommandOutput {
            stdout: String::from("v12.0.0\n"),
            stderr: String::default(),
        }),
        "ocaml -vnum" => Some(CommandOutput {
            stdout: String::from("4.10.0\n"),
            stderr: String::default(),
        }),
        "odin version" => Some(CommandOutput {
            stdout: String::from("odin version dev-2024-03:fc587c507\n"),
            stderr: String::default(),
        }),
        "opa version" => Some(CommandOutput {
            stdout: String::from(
                "Version: 0.44.0
Build Commit: e8d488f
Build Timestamp: 2022-09-07T23:50:25Z
Build Hostname: 119428673f4c
Go Version: go1.19.1
Platform: linux/amd64
WebAssembly: unavailable
",
            ),
            stderr: String::default(),
        }),
        "opam switch show --safe" => Some(CommandOutput {
            stdout: String::from("default\n"),
            stderr: String::default(),
        }),
        "typst --version" => Some(CommandOutput {
            stdout: String::from("typst 0.10 (360cc9b9)"),
            stderr: String::default(),
        }),

        "perl -e printf q#%vd#,$^V;" => Some(CommandOutput {
            stdout: String::from("5.26.1"),
            stderr: String::default(),
        }),
        "php -nr echo PHP_MAJOR_VERSION.'.'.PHP_MINOR_VERSION.'.'.PHP_RELEASE_VERSION;" => {
            Some(CommandOutput {
                stdout: String::from("7.3.8"),
                stderr: String::default(),
            })
        }
        "pijul channel" => Some(CommandOutput {
            stdout: String::from("  main\n* tributary-48198"),
            stderr: String::default(),
        }),
        "pijul channel new tributary-48198" => Some(CommandOutput {
            stdout: String::default(),
            stderr: String::default(),
        }),
        "pijul channel switch tributary-48198" => Some(CommandOutput {
            stdout: String::from("Outputting repository ↖"),
            stderr: String::default(),
        }),
        "pixi --version" => Some(CommandOutput {
            stdout: String::from("pixi 0.33.0"),
            stderr: String::default(),
        }),
        "pulumi version" => Some(CommandOutput {
            stdout: String::from("1.2.3-ver.1631311768+e696fb6c"),
            stderr: String::default(),
        }),
        "purs --version" => Some(CommandOutput {
            stdout: String::from("0.13.5\n"),
            stderr: String::default(),
        }),
        "pyenv version-name" => Some(CommandOutput {
            stdout: String::from("system\n"),
            stderr: String::default(),
        }),
        "python --version" => None,
        "python2 --version" => Some(CommandOutput {
            stdout: String::default(),
            stderr: String::from("Python 2.7.17\n"),
        }),
        "python3 --version" => Some(CommandOutput {
            stdout: String::from("Python 3.8.0\n"),
            stderr: String::default(),
        }),
        "quarto --version" => Some(CommandOutput {
            stdout: String::from("1.4.549\n"),
            stderr: String::default(),
        }),
        "R --version" => Some(CommandOutput {
            stdout: String::default(),
            stderr: String::from(
                r#"R version 4.1.0 (2021-05-18) -- "Camp Pontanezen"
Copyright (C) 2021 The R Foundation for Statistical Computing
Platform: x86_64-w64-mingw32/x64 (64-bit)\n

R is free software and comes with ABSOLUTELY NO WARRANTY.
You are welcome to redistribute it under the terms of the
GNU General Public License versions 2 or 3.
For more information about these matters see
https://www.gnu.org/licenses/."#,
            ),
        }),
        "raku --version" => Some(CommandOutput {
            stdout: String::from(
                "\
Welcome to Rakudo™ v2021.12.
Implementing the Raku® Programming Language v6.d.
Built on MoarVM version 2021.12.\n",
            ),
            stderr: String::default(),
        }),
        "red --version" => Some(CommandOutput {
            stdout: String::from("0.6.4\n"),
            stderr: String::default(),
        }),
        "ruby -v" => Some(CommandOutput {
            stdout: String::from("ruby 2.5.1p57 (2018-03-29 revision 63029) [x86_64-linux-gnu]\n"),
            stderr: String::default(),
        }),
        "solc --version" => Some(CommandOutput {
            stdout: String::from(
                "solc, the solidity compiler commandline interface
Version: 0.8.16+commit.07a7930e.Linux.g++",
            ),
            stderr: String::default(),
        }),
        "solcjs --version" => Some(CommandOutput {
            stdout: String::from("0.8.15+commit.e14f2714.Emscripten.clang"),
            stderr: String::default(),
        }),
        "swift --version" => Some(CommandOutput {
            stdout: String::from(
                "\
Apple Swift version 5.2.2 (swiftlang-1103.0.32.6 clang-1103.0.32.51)
Target: x86_64-apple-darwin19.4.0\n",
            ),
            stderr: String::default(),
        }),
        // `swift-frontend` is tried before the driver (see swift module);
        // mock it as missing so tests exercise the `swift` fallback by default.
        "swift-frontend --version" => None,
        "xcrun --find swift-frontend" => None,
        "vagrant --version" => Some(CommandOutput {
            stdout: String::from("Vagrant 2.2.10\n"),
            stderr: String::default(),
        }),
        "v version" => Some(CommandOutput {
            stdout: String::from("V 0.2 30c0659"),
            stderr: String::default(),
        }),
        _ if cmd.as_ref() == "xmake"
            && matches!(args, [flag, file, version]
                if flag.as_ref() == "-F"
                    && version.as_ref() == "--version"
                    && std::path::Path::new(file.as_ref()).is_file()) =>
        {
            Some(CommandOutput {
                stdout: String::from(
                    r"xmake v2.9.5+HEAD.0db4fe6, A cross-platform build utility based on Lua
Copyright (C) 2015-present Ruki Wang, tboox.org, xmake.io
                         _
    __  ___ __  __  __ _| | ______
    \ \/ / |  \/  |/ _  | |/ / __ \
     >  <  | \__/ | /_| |   <  ___/
    /_/\_\_|_|  |_|\__ \|_|\_\____|
                         by ruki, xmake.io
    👉  Manual: https://xmake.io/#/getting_started
    🙏  Donate: https://xmake.io/#/sponsor",
                ),
                stderr: String::default(),
            })
        }
        "zig version" => Some(CommandOutput {
            stdout: String::from("0.6.0\n"),
            stderr: String::default(),
        }),
        "cmake --version" => Some(CommandOutput {
            stdout: String::from(
                "\
cmake version 3.17.3

CMake suite maintained and supported by Kitware (kitware.com/cmake).\n",
            ),
            stderr: String::default(),
        }),
        "dotnet --version" => Some(CommandOutput {
            stdout: String::from("3.1.103"),
            stderr: String::default(),
        }),
        "dotnet --list-sdks" => Some(CommandOutput {
            stdout: String::from("3.1.103 [/usr/share/dotnet/sdk]"),
            stderr: String::default(),
        }),
        "terraform version" => Some(CommandOutput {
            stdout: String::from("Terraform v0.12.14\n"),
            stderr: String::default(),
        }),
        s if s.starts_with("erl -noshell -eval") => Some(CommandOutput {
            stdout: String::from("22.1.3\n"),
            stderr: String::default(),
        }),
        s if s.starts_with("jj --color never") => crate::context::mock_jj_cmd(s),
        _ => return None,
    };
    Some(out)
}

/// Wraps ANSI color escape sequences in the shell-appropriate wrappers.
/// Many shells cannot deal with raw unprintable characters and miscompute the cursor position,
/// leading to strange visual bugs like duplicated/missing chars. This function wraps every
/// control sequence, as a terminal parses it, in shell-specific escapes to avoid these problems.
pub fn wrap_colorseq_for_shell(ansi: String, shell: Shell) -> String {
    let (beg, end) = match shell {
        // \[ and \]
        Shell::Bash => ("\u{5c}\u{5b}", "\u{5c}\u{5d}"),
        // %{ and %}
        Shell::Tcsh | Shell::Zsh => ("\u{25}\u{7b}", "\u{25}\u{7d}"),
        _ => return ansi,
    };

    let printables = anstream::adapter::strip_str(&ansi)
        .map(|printable| (printable.as_ptr().addr() - ansi.as_ptr().addr(), printable));
    let mut wrapped = String::with_capacity(ansi.len());
    let mut drawn = 0;
    // Each printable run after the controls before it, and the controls left.
    for (mut start, mut printable) in printables.chain([(ansi.len(), "")]) {
        // Bash escaping wrote a terminator's backslash as four; all belong to it.
        if shell == Shell::Bash
            && ansi[drawn..start].ends_with("\x1b\\")
            && let Some(rest) = printable.strip_prefix(r"\\\")
        {
            start += printable.len() - rest.len();
            printable = rest;
        }
        let controls = &ansi[drawn..start];
        if !controls.is_empty() {
            wrapped.push_str(beg);
            wrapped.push_str(controls);
            wrapped.push_str(end);
        }
        wrapped.push_str(printable);
        drawn = start + printable.len();
    }
    wrapped
}

fn internal_exec_cmd<T: AsRef<OsStr> + Debug, U: AsRef<OsStr> + Debug>(
    cmd: T,
    args: &[U],
    time_limit: Duration,
) -> Option<CommandOutput> {
    let mut cmd = create_command(cmd).ok()?;
    cmd.args(args);
    run_command(&mut cmd, None, Some(time_limit), false).ok()
}

/// Run a command to completion, optionally writing `stdin` to it.
/// Invalid UTF-8 in the output of a successful command is an error unless `lossy` is set.
pub fn run_command(
    cmd: &mut Command,
    stdin: Option<&[u8]>,
    time_limit: Option<Duration>,
    lossy: bool,
) -> std::result::Result<CommandOutput, CommandError> {
    let start = Instant::now();
    let program = cmd.get_program().to_owned();
    let io_error = |error| {
        log::info!("Executing command {program:?} failed by: {error:?}");
        CommandError::Io(error)
    };

    if stdin.is_some() {
        cmd.stdin(Stdio::piped());
    }
    let mut process = spawn(cmd).map_err(io_error)?;
    let output = std::thread::scope(|scope| {
        if let (Some(input), Some(mut pipe)) = (stdin, process.stdin.take()) {
            let program = &program;
            scope.spawn(move || {
                if let Err(error) = pipe.write_all(input) {
                    log::info!("Failed to write stdin to {program:?}: {error:?}");
                }
            });
        }

        let mut control = process.controlled_with_output();
        if let Some(time_limit) = time_limit {
            control = control.time_limit(time_limit).terminate_for_timeout();
        }
        control.wait().map_err(io_error)
    })?;

    let Some(output) = output else {
        log::warn!("Executing command {program:?} timed out.");
        log::warn!(
            "You can set command_timeout in your config to a higher value to allow longer-running commands to keep executing."
        );
        return Err(CommandError::TimedOut);
    };

    log::trace!(
        "stdout: {:?}, stderr: {:?}, exit code: \"{:?}\", took {:?}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
        output.status.code(),
        start.elapsed()
    );

    if !output.status.success() {
        return Err(CommandError::Failed {
            code: output.status.code(),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        });
    }

    let decode = |bytes: Vec<u8>| {
        if lossy {
            return Ok(String::from_utf8_lossy(&bytes).into_owned());
        }
        String::from_utf8(bytes).map_err(|error| {
            log::warn!("Unable to decode output of {program:?}: {error:?}");
            CommandError::Decode
        })
    };

    Ok(CommandOutput {
        stdout: decode(output.stdout)?,
        stderr: decode(output.stderr)?,
    })
}

// Render the time into a nice human-readable string
pub fn render_time(raw_millis: u64, show_millis: bool) -> String {
    duration::render_duration(
        raw_millis,
        show_millis,
        &crate::configs::cmd_duration::DurationFormat::default(),
    )
}

/// Formats an integer into a human-readable string using SI prefixes (k, M, G, T)
pub fn humanize_int(n: u64) -> String {
    if n < 1000 {
        return n.to_string();
    }

    let n = n as f64;
    let units = ["k", "M", "G", "T", "P", "E"];
    let mut unit_idx = 0;
    let mut val = n / 1000.0;

    // 999.5 and above would round to "1000" in the current unit, so promote it.
    while val >= 999.5 && unit_idx < units.len() - 1 {
        val /= 1000.0;
        unit_idx += 1;
    }

    if val < 10.0 {
        let s = format!("{:.1}{}", val, units[unit_idx]);
        if s.contains(".0") {
            s.replace(".0", "")
        } else {
            s
        }
    } else {
        format!("{:.0}{}", val, units[unit_idx])
    }
}

pub fn home_dir() -> Option<PathBuf> {
    dirs::home_dir()
}

/// Parse an XDG base directory environment variable.
/// Per the XDG Base Directory Specification, only absolute paths are valid;
/// unset, empty, or relative values are ignored.
pub fn xdg_dir_from_env_os(val: Option<std::ffi::OsString>) -> Option<PathBuf> {
    let path = PathBuf::from(val?);
    if path.is_absolute() {
        Some(path)
    } else {
        if !path.as_os_str().is_empty() {
            log::debug!("Ignoring relative XDG directory path: {path:?}");
        }
        None
    }
}

const HEXTABLE: &[char] = &[
    '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'a', 'b', 'c', 'd', 'e', 'f',
];

/// Encode a u8 slice into a hexadecimal string.
pub fn encode_to_hex(slice: &[u8]) -> String {
    // let mut j = 0;
    let mut dst = Vec::with_capacity(slice.len() * 2);
    for &v in slice {
        dst.push(HEXTABLE[(v >> 4) as usize] as u8);
        dst.push(HEXTABLE[(v & 0x0f) as usize] as u8);
    }
    String::from_utf8(dst).unwrap()
}

#[cfg(test)]
mod tests {
    use tempfile::tempdir;

    use super::*;

    #[test]
    fn render_time_test_0ms() {
        assert_eq!(render_time(0, true), "0ms");
    }
    #[test]
    fn render_time_test_0s() {
        assert_eq!(render_time(0, false), "0s");
    }
    #[test]
    fn render_time_test_500ms() {
        assert_eq!(render_time(500, true), "500ms");
    }
    #[test]
    fn render_time_test_499ms_no_millis() {
        assert_eq!(render_time(499, false), "0s");
    }
    #[test]
    fn render_time_test_500ms_no_millis() {
        assert_eq!(render_time(500, false), "1s");
    }
    #[test]
    fn render_time_test_10s() {
        assert_eq!(render_time(10_000, true), "10s");
    }
    #[test]
    fn render_time_test_10_5s() {
        assert_eq!(render_time(10_500, true), "10s500ms");
    }
    #[test]
    fn render_time_test_90s() {
        assert_eq!(render_time(90_000, true), "1m30s");
    }
    #[test]
    fn render_time_test_10110s() {
        assert_eq!(render_time(10_110_000, true), "2h48m30s");
    }
    #[test]
    fn render_time_test_1d() {
        assert_eq!(render_time(86_400_000, false), "1d");
    }

    #[test]
    fn test_humanize_int() {
        assert_eq!(humanize_int(0), "0");
        assert_eq!(humanize_int(999), "999");
        assert_eq!(humanize_int(1000), "1k");
        assert_eq!(humanize_int(1200), "1.2k");
        assert_eq!(humanize_int(10000), "10k");
        assert_eq!(humanize_int(100000), "100k");
        assert_eq!(humanize_int(1000000), "1M");
        assert_eq!(humanize_int(1500000), "1.5M");
    }

    #[test]
    fn test_humanize_int_rounding_crosses_unit_boundary() {
        assert_eq!(humanize_int(999_499), "999k");
        assert_eq!(humanize_int(999_500), "1M");
        assert_eq!(humanize_int(999_999), "1M");
        assert_eq!(humanize_int(999_500_000), "1G");
        assert_eq!(humanize_int(999_499_999), "999M");
        assert_eq!(humanize_int(999_999_999), "1G");
    }

    #[test]
    fn exec_mocked_command() {
        let result = exec_cmd(
            "dummy_command",
            &[] as &[&OsStr],
            Duration::from_millis(DEFAULT_COMMAND_TIMEOUT_MS),
        );
        let expected = Some(CommandOutput {
            stdout: String::from("stdout ok!\n"),
            stderr: String::from("stderr ok!\n"),
        });

        assert_eq!(result, expected);
    }

    // While the exec_cmd should work on Windows some of these tests assume a Unix-like
    // environment.

    #[test]
    #[cfg(not(windows))]
    fn exec_no_output() {
        let result = internal_exec_cmd(
            "true",
            &[] as &[&OsStr],
            Duration::from_millis(DEFAULT_COMMAND_TIMEOUT_MS),
        );
        let expected = Some(CommandOutput {
            stdout: String::new(),
            stderr: String::new(),
        });

        assert_eq!(result, expected);
    }

    #[test]
    #[cfg(not(windows))]
    fn exec_with_output_stdout() {
        let result = internal_exec_cmd(
            "/bin/sh",
            &["-c", "echo hello"],
            Duration::from_millis(DEFAULT_COMMAND_TIMEOUT_MS),
        );
        let expected = Some(CommandOutput {
            stdout: String::from("hello\n"),
            stderr: String::new(),
        });

        assert_eq!(result, expected);
    }

    #[test]
    #[cfg(not(windows))]
    fn exec_with_output_stderr() {
        let result = internal_exec_cmd(
            "/bin/sh",
            &["-c", "echo hello >&2"],
            Duration::from_millis(DEFAULT_COMMAND_TIMEOUT_MS),
        );
        let expected = Some(CommandOutput {
            stdout: String::new(),
            stderr: String::from("hello\n"),
        });

        assert_eq!(result, expected);
    }

    #[test]
    #[cfg(not(windows))]
    fn exec_with_output_both() {
        let result = internal_exec_cmd(
            "/bin/sh",
            &["-c", "echo hello; echo world >&2"],
            Duration::from_millis(DEFAULT_COMMAND_TIMEOUT_MS),
        );
        let expected = Some(CommandOutput {
            stdout: String::from("hello\n"),
            stderr: String::from("world\n"),
        });

        assert_eq!(result, expected);
    }

    #[test]
    #[cfg(not(windows))]
    fn exec_with_non_zero_exit_code() {
        let result = internal_exec_cmd(
            "false",
            &[] as &[&OsStr],
            Duration::from_millis(DEFAULT_COMMAND_TIMEOUT_MS),
        );
        let expected = None;

        assert_eq!(result, expected);
    }

    #[test]
    #[cfg(not(windows))]
    fn exec_slow_command() {
        let result = internal_exec_cmd(
            "sleep",
            &["500"],
            Duration::from_millis(DEFAULT_COMMAND_TIMEOUT_MS),
        );
        let expected = None;

        assert_eq!(result, expected);
    }

    #[cfg(target_vendor = "apple")]
    #[test]
    fn concurrent_shells_receive_eof_independently() {
        // Keep every other shell alive while the first one reads to EOF.
        let start = std::sync::Barrier::new(12);
        let mut shells = std::thread::scope(|scope| {
            let handles: Vec<_> = (0..12)
                .map(|_| {
                    scope.spawn(|| {
                        start.wait();
                        spawn(create_command("sh").unwrap().stdin(Stdio::piped())).unwrap()
                    })
                })
                .collect();
            handles
                .into_iter()
                .map(|h| h.join().unwrap())
                .collect::<Vec<_>>()
        });
        let results: Vec<_> = shells
            .iter_mut()
            .map(|shell| {
                shell.stdin.take().unwrap().write_all(b"exit 17").unwrap();
                shell
                    .controlled()
                    .time_limit(Duration::from_secs(5))
                    .terminate_for_timeout()
                    .wait()
                    .unwrap()
                    .and_then(|s| s.code())
            })
            .collect();
        assert_eq!(results, [Some(17); 12]);
    }

    #[test]
    fn test_color_sequence_wrappers() {
        for (ansi, zsh, bash) in [
            (
                "\x1b[31mred\x1b[0m",
                "%{\x1b[31m%}red%{\x1b[0m%}",
                "\\[\x1b[31m\\]red\\[\x1b[0m\\]",
            ),
            // A hyperlink, terminated either way, draws only its text.
            (
                "\x1b]8;;https://x\x1b\\aaa\x1b]8;;\x07|",
                "%{\x1b]8;;https://x\x1b\\%}aaa%{\x1b]8;;\x07%}|",
                "\\[\x1b]8;;https://x\x1b\\\\]aaa\\[\x1b]8;;\x07\\]|",
            ),
            ("\x1b[J", "%{\x1b[J%}", "\\[\x1b[J\\]"),
            // Bash escaped the backslash of a terminator, and all belong to it.
            (
                "\x1b]8;;x\x1b\\\\\\\\a",
                "%{\x1b]8;;x\x1b\\%}\\\\\\a",
                "\\[\x1b]8;;x\x1b\\\\\\\\\\]a",
            ),
            ("a\x07b", "a%{\x07%}b", "a\\[\x07\\]b"),
            ("one\ntwo", "one\ntwo", "one\ntwo"),
            ("herpaderp", "herpaderp", "herpaderp"),
            ("", "", ""),
        ] {
            assert_eq!(zsh, wrap_colorseq_for_shell(ansi.to_owned(), Shell::Zsh));
            assert_eq!(zsh, wrap_colorseq_for_shell(ansi.to_owned(), Shell::Tcsh));
            assert_eq!(bash, wrap_colorseq_for_shell(ansi.to_owned(), Shell::Bash));
            assert_eq!(ansi, wrap_colorseq_for_shell(ansi.to_owned(), Shell::Fish));
        }
    }

    #[test]
    fn bash_draws_a_prompt_as_the_terminal_is_given_it() {
        use crate::config::parse_style_string;
        use crate::painted::Painted;
        use crate::segment::Segment;

        let mut segments =
            Segment::from_text(None, "\x1b]8;;https://x\x1b\\a\\b$c`d\x1b]8;;\x1b\\ ");
        segments.extend(Segment::untrusted(
            parse_style_string("red", None),
            "\x1b]8;;https://x\x1b\\v\\1$x\x1b]8;;\x07\x1b[1m%",
        ));
        segments.extend(Segment::from_text(None, r"\a$b"));
        let painted = Painted::new(&segments, None);
        let prompt = wrap_colorseq_for_shell(painted.escaped_for(Shell::Bash), Shell::Bash);

        // An interactive bash marks where each control begins and ends.
        // Expanding a prompt with `@P` needs bash 4.4.
        let script = r#"[ -n "$BASH_VERSION" ] && printf '%s' "${1@P}""#;
        let arguments = ["--norc", "--noprofile", "-i", "-c", script, "bash", &prompt];
        let Some(output) = exec_cmd("bash", &arguments, Duration::from_secs(10)) else {
            eprintln!("bash is not here, or is not a version these tests can ask: skipped");
            return;
        };
        let drawn = painted.to_string();
        assert_eq!(drawn, output.stdout.replace(['\x01', '\x02'], ""));
        let unmarked: String = output
            .stdout
            .split('\x01')
            .map(|part| part.split_once('\x02').map_or(part, |(_, after)| after))
            .collect();
        assert_eq!(anstream::adapter::strip_str(&drawn).to_string(), unmarked);
    }

    #[test]
    fn test_get_command_string_output() {
        let case1 = CommandOutput {
            stdout: String::from("stdout"),
            stderr: String::from("stderr"),
        };
        assert_eq!(get_command_string_output(case1), "stdout");
        let case2 = CommandOutput {
            stdout: String::new(),
            stderr: String::from("stderr"),
        };
        assert_eq!(get_command_string_output(case2), "stderr");
    }

    #[test]
    fn sha1_hex() {
        assert_eq!(
            encode_to_hex(&[8, 13, 9, 189, 129, 94]),
            "080d09bd815e".to_string()
        );
    }

    #[test]
    fn test_write_file_atomic() -> Result<()> {
        // Create a temporary file for testing
        let tmp_dir = tempdir()?;
        let path = tmp_dir.path().join("test_config.toml");

        let expected = "test data";
        write_file_atomic(&path, expected, false).unwrap();

        let actual_data = read_file(&path)?;
        assert_eq!(actual_data, expected);

        tmp_dir.close()
    }

    #[test]
    fn test_write_file_atomic_already_exists() -> Result<()> {
        let tmp_dir = tempdir()?;
        let tmp_file_path = tmp_dir.path().join("test_config.toml");

        write_file(&tmp_file_path, "existing data")?;

        let err = write_file_atomic(&tmp_file_path, "should not contain this", false).unwrap_err();
        assert!(err.contains("--force"));

        let actual_data = read_file(&tmp_file_path)?;
        assert_eq!(actual_data, "existing data");

        tmp_dir.close()
    }

    #[test]
    fn test_write_file_atomic_overwrite() -> Result<()> {
        let tmp_dir = tempdir()?;
        let path = tmp_dir.path().join("test_config.toml");

        write_file(&path, "existing data")?;

        let expected = "test data";
        write_file_atomic(&path, expected, true).unwrap();

        let actual = read_file(&path)?;
        assert_eq!(actual, expected);

        tmp_dir.close()
    }

    #[test]
    fn read_file_rejects_directories() -> Result<()> {
        let tmp_dir = tempfile::tempdir()?;

        let error = read_file(tmp_dir.path()).unwrap_err();

        assert_eq!(error.kind(), ErrorKind::InvalidData);
        assert!(error.to_string().contains("is not a file"));
        tmp_dir.close()
    }

    #[test]
    fn read_file_rejects_files_larger_than_100_mib() -> Result<()> {
        let tmp_dir = tempdir()?;
        let tmp_file = tmp_dir.path().join("large-file");
        let file = std::fs::File::create(&tmp_file)?;
        file.set_len(MAX_FILE_SIZE + 1)?;

        let error = read_file(&tmp_file).unwrap_err();

        assert_eq!(error.kind(), ErrorKind::InvalidData);
        assert!(error.to_string().contains("is too large"));
        tmp_dir.close()
    }

    #[cfg(unix)]
    #[test]
    fn read_file_rejects_non_regular_files() -> Result<()> {
        use nix::sys::stat::Mode;
        use std::sync::mpsc::channel;

        let tmp_dir = tempdir()?;
        let fifo = tmp_dir.path().join("package.json");
        nix::unistd::mkfifo(&fifo, Mode::S_IRUSR)?;

        // A blocked `open` cannot be interrupted from this thread, so read from a
        // worker and fail the test instead of hanging the suite if it does not return.
        let (tx, rx) = channel();
        std::thread::spawn(move || tx.send(read_file(fifo)));

        let error = rx
            .recv_timeout(Duration::from_secs(10))
            .expect("read_file blocked on a FIFO")
            .unwrap_err();

        assert_eq!(error.kind(), ErrorKind::InvalidData);
        assert!(error.to_string().contains("is not a file"));
        tmp_dir.close()
    }

    /// Symlinked config files, such as a `package.json` or `.haxerc` kept in a
    /// dotfiles repository, must keep working.
    #[cfg(unix)]
    #[test]
    fn read_file_follows_symlinks_to_files() -> Result<()> {
        let tmp_dir = tempdir()?;
        let target = tmp_dir.path().join("target.json");
        write_file(&target, r#"{"version":"1.2.3"}"#)?;
        let package_json = tmp_dir.path().join("package.json");
        std::os::unix::fs::symlink(&target, &package_json)?;

        assert_eq!(read_file(&package_json)?, r#"{"version":"1.2.3"}"#);

        tmp_dir.close()
    }
}
