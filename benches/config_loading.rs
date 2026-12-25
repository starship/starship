//! Benchmark current Rust module configuration loading.
//!
//! Run with `cargo bench --bench config_loading`. Only parsing groups include TOML parsing.

use std::sync::OnceLock;

use starship::{
    config::{ConfigFragment, ModuleConfig},
    configs::rust::RustConfig,
};
use toml::Value;

#[global_allocator]
static ALLOC: divan::AllocProfiler = divan::AllocProfiler::system();

const FIXTURES: [(&str, &str); 4] = [
    ("default", ""),
    (
        "partial",
        "style = 'bold yellow'\ndetect_files = ['Cargo.lock']",
    ),
    (
        "full",
        "format = '[$symbol]($style)'\nversion_format = 'v${major}'\nsymbol = 'Rust '\nstyle = 'green'\ndisabled = true\ndetect_extensions = ['rs', 'rlib']\ndetect_files = ['Cargo.toml', 'Cargo.lock']\ndetect_folders = ['src', 'target']",
    ),
    (
        "long",
        "format = 'a long custom format well beyond inline storage limits'\nsymbol = '🦀🦀🦀🦀🦀🦀🦀'\ndetect_files = ['a-long-custom-project-detection-filename.toml']",
    ),
];

static INPUTS: OnceLock<Vec<Value>> = OnceLock::new();

fn input(index: usize) -> &'static Value {
    &INPUTS.get().expect("fixtures initialized in main")[index]
}

fn main() {
    let values = FIXTURES
        .iter()
        .map(|(_, text)| Value::Table(toml::from_str(text).expect("valid TOML fixture")))
        .collect();
    INPUTS.set(values).expect("fixtures initialized once");
    for (index, (_, text)) in FIXTURES.iter().enumerate() {
        assert_eq!(
            RustConfig::from_config(input(index)).unwrap(),
            RustConfig::from_toml_str(text).unwrap()
        );
    }
    divan::black_box(RustConfig::try_load_cow(None));
    divan::main();
}

macro_rules! config_benches {
    ($group:ident, $index:expr) => {
        #[divan::bench_group]
        mod $group {
            use super::*;

            #[divan::bench]
            fn load() {
                divan::black_box(RustConfig::from_config(divan::black_box(input($index))).unwrap());
            }

            #[divan::bench_group]
            mod parsing {
                use super::*;

                #[divan::bench]
                fn via_table() {
                    let value =
                        Value::Table(toml::from_str(divan::black_box(FIXTURES[$index].1)).unwrap());
                    divan::black_box(RustConfig::from_config(&value).unwrap());
                }

                #[divan::bench]
                fn direct() {
                    divan::black_box(
                        RustConfig::from_toml_str(divan::black_box(FIXTURES[$index].1)).unwrap(),
                    );
                }
            }
        }
    };
}

config_benches!(default, 0);
config_benches!(partial, 1);
config_benches!(full, 2);
config_benches!(long, 3);

#[divan::bench_group]
mod missing_config {
    use super::*;

    #[divan::bench]
    fn static_default_warm() {
        divan::black_box(RustConfig::try_load_cow(divan::black_box(None)));
    }

    #[divan::bench]
    fn construct_default() {
        divan::black_box(RustConfig::default());
    }
}
