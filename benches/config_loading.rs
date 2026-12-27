//! Benchmark current Rust module configuration loading and hybrid config parsing.
//!
//! Run with `cargo bench --bench config_loading`. Only parsing groups include TOML parsing.

use std::sync::OnceLock;

use starship::{
    config::{ConfigFragment, ModuleConfig, StarshipConfig},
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

const HYBRID_FIXTURES: [(&str, &str); 2] = [
    (
        "preset",
        include_str!("../docs/public/presets/toml/tokyo-night.toml"),
    ),
    (
        "many_modules",
        r#"
add_newline = false
format = "$all$character"

[character]
success_symbol = "[>](bold green)"

[python]
symbol = "PY "

[git_branch]
style = "bold purple"

[rust]
symbol = "Rust "
detect_files = ["Cargo.toml", "Cargo.lock"]
detect_extensions = ["rs", "rlib"]

[cpp]
symbol = "C++ "
detect_files = ["CMakeLists.txt", "Makefile"]

[nodejs]
symbol = "JS "
detect_files = ["package.json"]

[golang]
symbol = "Go "
detect_folders = ["src"]

[zig]
symbol = "Zig "
detect_files = ["build.zig"]

[fortran]
symbol = "F "
detect_files = ["Makefile"]

[c]
symbol = "C "
detect_files = ["Makefile"]
"#,
    ),
];

macro_rules! hybrid_config_benches {
    ($name:ident, $index:expr) => {
        #[divan::bench_group(name = stringify!($name))]
        mod $name {
            use super::*;

            #[divan::bench]
            fn typed() {
                divan::black_box(
                    StarshipConfig::from_toml_str(divan::black_box(HYBRID_FIXTURES[$index].1))
                        .unwrap(),
                );
            }

            #[divan::bench]
            fn table() {
                let table: toml::Table =
                    toml::from_str(divan::black_box(HYBRID_FIXTURES[$index].1)).unwrap();
                divan::black_box(table);
            }
        }
    };
}

hybrid_config_benches!(hybrid_preset, 0);
hybrid_config_benches!(hybrid_many_modules, 1);
