//! Benchmark Starship's format-string parser.
//!
//! Run with `cargo bench --bench formatter_parser`.

use std::fmt;

use starship::formatter::parser::parse;

/// A format string to parse, named after what it exercises.
struct Fixture {
    name: &'static str,
    input: String,
}

impl fmt::Debug for Fixture {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name)
    }
}

fn fixture(name: &'static str, input: impl Into<String>) -> Fixture {
    Fixture {
        name,
        input: input.into(),
    }
}

const PROMPT: &str = concat!(
    "($username@$hostname )[$directory]($style) ($git_branch$git_status )",
    "[$rust$python$nodejs$golang$java]($style) [${env:HOME} $time]($style) ",
    "($status$cmd_duration )[$character]($style) ",
);

fn valid() -> Vec<Fixture> {
    vec![
        fixture("short", "$directory"),
        fixture("typical", "[$symbol($version )]($style)"),
        fixture(
            "status",
            "\\[$pipestatus\\] => [$symbol$common_meaning$signal_name$maybe_int]($style) ",
        ),
        fixture(
            "git_status",
            "[[(*$conflicted$untracked$modified$staged$renamed$deleted)](218) ($ahead_behind$stashed)]($style)",
        ),
        fixture(
            "scoped_conditional",
            "($username@$hostname )[$directory($path)]($style) ${env:HOST} [${custom:value}](fg:blue bg:black bold)",
        ),
        fixture(
            "escaped_text",
            "\\[foo\\] \\(bar\\) \\$baz \\\\ [$x](fg:red)",
        ),
        fixture("long", PROMPT.repeat(4)),
        fixture("large", PROMPT.repeat(15)),
    ]
}

fn invalid() -> Vec<Fixture> {
    vec![
        fixture("unclosed_group", "[foo](bar"),
        fixture("bad_escape", "foo\\q"),
        fixture("unterminated_scope", "${unterminated"),
        fixture("dangling_variable", "$"),
    ]
}

#[divan::bench(args = valid())]
fn parse_valid(fixture: &Fixture) {
    divan::black_box(parse(divan::black_box(&fixture.input)).expect("valid fixture"));
}

#[divan::bench(args = invalid())]
fn parse_invalid(fixture: &Fixture) {
    assert!(
        parse(divan::black_box(&fixture.input)).is_err(),
        "invalid fixture accepted"
    );
}

fn main() {
    divan::main();
}
