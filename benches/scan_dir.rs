//! Run with `cargo bench --bench scan_dir`. Fresh scans include worker startup
//! and filesystem access, so compare them on the same machine and filesystem.

use starship::context::{Context, Properties, Shell, Target};
use std::{fs, path::Path};

fn main() {
    divan::main();
}

fn fixture(files: usize, folders: usize) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for i in 0..files {
        fs::File::create(dir.path().join(format!("module{i}.test.rs"))).unwrap();
    }
    for i in 0..folders {
        fs::create_dir(dir.path().join(format!("folder{i}"))).unwrap();
    }
    dir
}

fn context(path: &Path) -> Context<'static> {
    let mut ctx = Context::new_with_shell_and_path(
        Properties::default(),
        Shell::Unknown,
        Target::Main,
        path.to_owned(),
        path.to_owned(),
        Default::default(),
    );
    // Avoid measuring partial scans under the user's configured timeout.
    ctx.root_config.scan_timeout = 30_000;
    // Keep scan behavior independent of the user's Starship config.
    ctx.root_config.follow_symlinks = true;
    ctx
}

// (files, folders). Compare equal entry counts, including a workspace root
// like gitoxide's (29 files, 84 folders) and a roughly 4:1 mix across its tree.
#[divan::bench(args = [(0, 0), (32, 0), (26, 6), (113, 0), (29, 84), (1000, 0), (800, 200)])]
fn fresh_scan(bencher: divan::Bencher, (files, folders): (usize, usize)) {
    let dir = fixture(files, folders);
    bencher
        .with_inputs(|| context(dir.path()))
        .bench_local_refs(|ctx| {
            divan::black_box(ctx.dir_contents().unwrap());
        });
}

#[divan::bench]
fn cached_match(bencher: divan::Bencher) {
    let dir = fixture(800, 200);
    let ctx = context(dir.path());
    let contents = ctx.dir_contents().unwrap();
    assert_eq!(contents.files().count(), 800);
    assert!(contents.has_folder("folder0"));
    bencher.bench_local(|| {
        ctx.try_begin_scan()
            .unwrap()
            .set_extensions(&["js", "ts"])
            .set_files(&["package.json", "!deno.json"])
            .set_folders(&["folder0"])
            .is_match()
    });
}
