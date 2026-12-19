//! In-memory command and binary lookup caching for Starship.

use parking_lot::Mutex;
use sha1::{Digest, Sha1};
use std::{
    collections::HashMap,
    ffi::{OsStr, OsString},
    path::{Component, Path, PathBuf, Prefix},
    sync::{Arc, OnceLock},
};

use crate::utils::{CommandOutput, env::Env};

/// A 20-byte SHA-1 digest of the process/context environment variables,
/// computed with unambiguous length-prefixed framing.
pub type EnvHash = [u8; 20];

fn update_len_prefixed(hasher: &mut Sha1, bytes: &[u8]) {
    hasher.update((bytes.len() as u64).to_le_bytes());
    hasher.update(bytes);
}

fn update_os_str(hasher: &mut Sha1, value: &OsStr) {
    update_len_prefixed(hasher, value.as_encoded_bytes());
}

#[allow(dead_code)]
fn update_path(hasher: &mut Sha1, path: &Path) {
    for component in path.components() {
        match component {
            Component::Prefix(prefix) => {
                hasher.update([0]);
                match prefix.kind() {
                    Prefix::Verbatim(s) => {
                        hasher.update([0]);
                        update_os_str(hasher, s);
                    }
                    Prefix::VerbatimUNC(server, share) => {
                        hasher.update([1]);
                        update_os_str(hasher, server);
                        update_os_str(hasher, share);
                    }
                    Prefix::VerbatimDisk(disk) => {
                        hasher.update([2, disk]);
                    }
                    Prefix::DeviceNS(s) => {
                        hasher.update([3]);
                        update_os_str(hasher, s);
                    }
                    Prefix::UNC(server, share) => {
                        hasher.update([4]);
                        update_os_str(hasher, server);
                        update_os_str(hasher, share);
                    }
                    Prefix::Disk(disk) => {
                        hasher.update([5, disk]);
                    }
                }
            }
            Component::RootDir => hasher.update([1]),
            Component::CurDir => hasher.update([2]),
            Component::ParentDir => hasher.update([3]),
            Component::Normal(s) => {
                hasher.update([4]);
                update_os_str(hasher, s);
            }
        }
    }
    hasher.update([0xff]);
}

/// Compute a collision-resistant hash of the environment.
pub fn compute_env_hash(env: &Env<'_>) -> EnvHash {
    let mut vars: Vec<(OsString, OsString)> = env.vars_os();
    vars.sort_unstable();

    let mut hasher = Sha1::new();
    hasher.update((vars.len() as u64).to_le_bytes());
    for (k, v) in vars {
        update_os_str(&mut hasher, &k);
        update_os_str(&mut hasher, &v);
    }

    hasher.finalize().into()
}

/// Key for caching binary resolution (`which`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BinaryCacheKey {
    pub binary_name: OsString,
    pub current_dir: PathBuf,
    pub env_hash: EnvHash,
}

/// Key for caching command execution output.
///
/// Arguments are stored as a `Vec<OsString>` (which hashes element count + per-element
/// length prefixes in standard library `Hash` and compares element-by-element in `Eq`),
/// preventing any delimiter-joining collisions (e.g. `["a b", "c"]` vs `["a", "b c"]`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CommandCacheKey {
    pub binary: PathBuf,
    pub args: Vec<OsString>,
    pub current_dir: PathBuf,
    pub env_hash: EnvHash,
}

impl CommandCacheKey {
    /// Compute a 20-byte SHA-1 digest of this key using length-prefixed framing.
    /// Useful for fixed-size key storage or persistent Stage 2 caching.
    #[allow(dead_code)]
    pub fn digest(&self) -> [u8; 20] {
        let mut hasher = Sha1::new();

        update_path(&mut hasher, &self.binary);

        hasher.update((self.args.len() as u64).to_le_bytes());
        for arg in &self.args {
            update_os_str(&mut hasher, arg);
        }

        update_path(&mut hasher, &self.current_dir);

        hasher.update(self.env_hash);

        hasher.finalize().into()
    }
}

type BinarySlot = Arc<OnceLock<Option<PathBuf>>>;
type CommandSlot = Arc<OnceLock<Option<CommandOutput>>>;

/// Thread-safe, single-execution cache for binary lookups and command outputs.
#[derive(Default)]
pub struct CommandCache {
    binaries: Mutex<HashMap<BinaryCacheKey, BinarySlot>>,
    commands: Mutex<HashMap<CommandCacheKey, CommandSlot>>,
}

impl CommandCache {
    pub fn new() -> Self {
        Self::default()
    }

    /// Resolve a binary path or return the cached resolution result.
    /// Concurrent lookups for the same key wait on the same `OnceLock`.
    pub fn get_or_resolve_binary<F>(
        &self,
        binary_name: &OsStr,
        current_dir: &Path,
        env_hash: EnvHash,
        resolve: F,
    ) -> Option<PathBuf>
    where
        F: FnOnce() -> Option<PathBuf>,
    {
        let key = BinaryCacheKey {
            binary_name: binary_name.to_os_string(),
            current_dir: current_dir.to_path_buf(),
            env_hash,
        };

        let slot = {
            let mut map = self.binaries.lock();
            Arc::clone(map.entry(key).or_insert_with(|| Arc::new(OnceLock::new())))
        };

        slot.get_or_init(resolve).clone()
    }

    /// Execute a command or return its cached output (including `None` on failure/timeout).
    /// Concurrent executions for the same key wait on the same `OnceLock`.
    pub fn get_or_exec_cmd<U, F>(
        &self,
        binary: PathBuf,
        args: &[U],
        current_dir: &Path,
        env_hash: EnvHash,
        exec: F,
    ) -> Option<CommandOutput>
    where
        U: AsRef<OsStr>,
        F: FnOnce(&Path) -> Option<CommandOutput>,
    {
        let key = CommandCacheKey {
            binary,
            args: args.iter().map(|a| a.as_ref().to_os_string()).collect(),
            current_dir: current_dir.to_path_buf(),
            env_hash,
        };

        let (slot, binary_path) = {
            let mut map = self.commands.lock();
            let bin = key.binary.clone();
            let slot = Arc::clone(map.entry(key).or_insert_with(|| Arc::new(OnceLock::new())));
            (slot, bin)
        };

        slot.get_or_init(|| exec(&binary_path)).clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn command_key_prevents_argument_joining_collisions() {
        let binary = PathBuf::from("/usr/bin/echo");
        let current_dir = PathBuf::from("/tmp");
        let env_hash = [0u8; 20];

        let key1 = CommandCacheKey {
            binary: binary.clone(),
            args: vec![OsString::from("a b"), OsString::from("c")],
            current_dir: current_dir.clone(),
            env_hash,
        };
        let key2 = CommandCacheKey {
            binary: binary.clone(),
            args: vec![OsString::from("a"), OsString::from("b c")],
            current_dir: current_dir.clone(),
            env_hash,
        };
        let key3 = CommandCacheKey {
            binary,
            args: vec![
                OsString::from("a"),
                OsString::from(""),
                OsString::from("b c"),
            ],
            current_dir,
            env_hash,
        };

        assert_ne!(key1, key2);
        assert_ne!(key2, key3);
        assert_ne!(key1.digest(), key2.digest());
        assert_ne!(key2.digest(), key3.digest());
    }

    #[test]
    fn command_key_digest_matches_path_equality() {
        let env_hash = [0u8; 20];

        let key1 = CommandCacheKey {
            binary: PathBuf::from("/usr/bin/echo"),
            args: vec![OsString::from("hi")],
            current_dir: PathBuf::from("/work"),
            env_hash,
        };
        let key2 = CommandCacheKey {
            binary: PathBuf::from("/usr/./bin//echo"),
            args: vec![OsString::from("hi")],
            current_dir: PathBuf::from("/work/"),
            env_hash,
        };
        let key3 = CommandCacheKey {
            binary: PathBuf::from("/usr/bin/echo"),
            args: vec![OsString::from("hi")],
            current_dir: PathBuf::from("/work/sub"),
            env_hash,
        };

        assert_eq!(key1, key2);
        assert_eq!(key1.digest(), key2.digest());
        assert_ne!(key1, key3);
        assert_ne!(key1.digest(), key3.digest());
    }

    #[test]
    fn command_cache_isolates_adversarial_arguments() {
        let cache = CommandCache::new();
        let bin = PathBuf::from("/bin/test");
        let dir = PathBuf::from("/work");
        let env_hash = [1u8; 20];
        let exec_count = AtomicUsize::new(0);

        let out1 = cache.get_or_exec_cmd(bin.clone(), &["--flag=a b", "c"], &dir, env_hash, |_| {
            exec_count.fetch_add(1, Ordering::SeqCst);
            Some(CommandOutput {
                stdout: "first".into(),
                stderr: String::new(),
            })
        });

        let out2 = cache.get_or_exec_cmd(bin.clone(), &["--flag=a", "b c"], &dir, env_hash, |_| {
            exec_count.fetch_add(1, Ordering::SeqCst);
            Some(CommandOutput {
                stdout: "second".into(),
                stderr: String::new(),
            })
        });

        // Re-query first command -> must hit cache
        let out1_cached = cache.get_or_exec_cmd(bin, &["--flag=a b", "c"], &dir, env_hash, |_| {
            exec_count.fetch_add(1, Ordering::SeqCst);
            Some(CommandOutput {
                stdout: "should not run".into(),
                stderr: String::new(),
            })
        });

        assert_eq!(out1.unwrap().stdout, "first");
        assert_eq!(out2.unwrap().stdout, "second");
        assert_eq!(out1_cached.unwrap().stdout, "first");
        assert_eq!(exec_count.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn command_cache_isolates_current_dir_and_env_hash() {
        let cache = CommandCache::new();
        let bin = PathBuf::from("/bin/tool");
        let dir_a = PathBuf::from("/dir/a");
        let dir_b = PathBuf::from("/dir/b");
        let env_1 = [1u8; 20];
        let env_2 = [2u8; 20];
        let exec_count = AtomicUsize::new(0);

        let _ = cache.get_or_exec_cmd(bin.clone(), &["--version"], &dir_a, env_1, |_| {
            exec_count.fetch_add(1, Ordering::SeqCst);
            Some(CommandOutput {
                stdout: "dir_a_env_1".into(),
                stderr: String::new(),
            })
        });

        // Different current_dir -> cache miss
        let out_dir_b = cache.get_or_exec_cmd(bin.clone(), &["--version"], &dir_b, env_1, |_| {
            exec_count.fetch_add(1, Ordering::SeqCst);
            Some(CommandOutput {
                stdout: "dir_b_env_1".into(),
                stderr: String::new(),
            })
        });

        // Different env_hash -> cache miss
        let out_env_2 = cache.get_or_exec_cmd(bin, &["--version"], &dir_a, env_2, |_| {
            exec_count.fetch_add(1, Ordering::SeqCst);
            Some(CommandOutput {
                stdout: "dir_a_env_2".into(),
                stderr: String::new(),
            })
        });

        assert_eq!(out_dir_b.unwrap().stdout, "dir_b_env_1");
        assert_eq!(out_env_2.unwrap().stdout, "dir_a_env_2");
        assert_eq!(exec_count.load(Ordering::SeqCst), 3);
    }

    #[test]
    fn command_cache_caches_negative_results() {
        let cache = CommandCache::new();
        let bin = PathBuf::from("/bin/failing");
        let dir = PathBuf::from("/work");
        let env_hash = [0u8; 20];
        let exec_count = AtomicUsize::new(0);

        for _ in 0..3 {
            let res = cache.get_or_exec_cmd(bin.clone(), &["--fail"], &dir, env_hash, |_| {
                exec_count.fetch_add(1, Ordering::SeqCst);
                None
            });
            assert!(res.is_none());
        }

        assert_eq!(exec_count.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn env_hash_prevents_boundary_collisions() {
        let mut env1 = Env::default();
        env1.insert("A", "1\nB=2".to_string());

        let mut env2 = Env::default();
        env2.insert("A", "1".to_string());
        env2.insert("B", "2".to_string());

        let mut env3 = Env::default();
        env3.insert("AB", "1".to_string());

        let mut env4 = Env::default();
        env4.insert("A", "B1".to_string());

        assert_ne!(compute_env_hash(&env1), compute_env_hash(&env2));
        assert_ne!(compute_env_hash(&env3), compute_env_hash(&env4));
    }
}
