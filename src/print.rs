use clap::{ValueEnum, builder::PossibleValue};
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{Debug, Write as FmtWrite};
use std::io::{self, Write};
use std::ops::Range;
use std::panic::{self, AssertUnwindSafe};
use std::path::PathBuf;
use std::time::Duration;
use terminal_size::terminal_size;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

use crate::configs::PROMPT_ORDER;
use crate::context::{Context, Properties, Shell, Target};
use crate::formatter::{StringFormatter, VariableHolder};
use crate::module::Module;
use crate::modules;
use crate::painted::Painted;
use crate::parallel;
use crate::segment::Segment;
use crate::shadow;
use crate::utils::wrap_colorseq_for_shell;

pub struct Grapheme<'a>(pub &'a str);

impl Grapheme<'_> {
    pub fn width(&self) -> usize {
        self.0.width_graphemes()
    }
}

pub trait UnicodeWidthGraphemes {
    fn width_graphemes(&self) -> usize;
}

impl<T> UnicodeWidthGraphemes for T
where
    T: AsRef<str>,
{
    /// Columns a terminal draws the text in, measured whole so that controls
    /// cannot split a grapheme.
    fn width_graphemes(&self) -> usize {
        printable(self.as_ref()).width()
    }
}

/// What a terminal draws of `text`: all of it but its controls. Text without
/// controls is borrowed, not copied.
pub fn printable(text: &str) -> Cow<'_, str> {
    let mut chunks = anstream::adapter::strip_str(text);
    let mut printable = Cow::Borrowed(chunks.next().unwrap_or_default());
    for chunk in chunks {
        printable.to_mut().push_str(chunk);
    }
    printable
}

#[test]
fn test_grapheme_aware_width() {
    // A family of four, joined, is drawn as one.
    assert_eq!(2, "👩‍👩‍👦‍👦".width_graphemes());
    assert_eq!(1, "Ü".width_graphemes());
    assert_eq!(11, "normal text".width_graphemes());
    // Magenta string test
    assert_eq!(11, "\x1B[35;6mnormal text".width_graphemes());
    // A hyperlink, a window title and a true color draw only their text.
    assert_eq!(
        4,
        "\x1b]8;;https://x\x1b\\link\x1b]8;;\x1b\\\x1b]0;title\x07\x1b[38:2::1:2:3m"
            .width_graphemes()
    );
}

#[test]
fn text_without_controls_is_printed_as_it_is() {
    assert!(matches!(printable("plain"), Cow::Borrowed("plain")));
    assert!(matches!(printable(""), Cow::Borrowed("")));
    assert_eq!("ab", printable("a\x1b[31mb"));
}

#[test]
fn a_grapheme_is_as_wide_as_a_terminal_draws_it() {
    for (grapheme, width) in [
        ("\u{2764}\u{fe0f}", 2),
        ("1\u{fe0f}\u{20e3}", 2),
        ("\u{1f1fa}\u{1f1f3}", 2),
        ("\u{1f469}\u{200d}\u{1f469}\u{200d}\u{1f466}", 2),
        ("U\u{308}", 1),
        ("\u{ac01}", 2),
    ] {
        assert_eq!(width, Grapheme(grapheme).width(), "{grapheme:?}");
        assert_eq!(
            width * 3,
            grapheme.repeat(3).width_graphemes(),
            "{grapheme:?}"
        );
    }
}

#[test]
fn controls_inside_a_grapheme_preserve_its_width() {
    for plain in ["👩‍👩‍👦‍👦", "Ü", "🇺🇳", "각"] {
        for control in [
            "\x1b[31m",
            "\x1b[38:2::1:2:3m",
            "\x1b]8;;https://x\x1b\\",
            "\x1b]0;title\x07",
            "\x07",
        ] {
            let interleaved = plain
                .chars()
                .map(|character| format!("{character}{control}"))
                .collect::<String>();
            let inserted = plain.char_indices().map(|(boundary, _)| {
                format!("{}{control}{}", &plain[..boundary], &plain[boundary..])
            });
            for controlled in inserted.chain([interleaved]) {
                assert_eq!(
                    plain.width_graphemes(),
                    controlled.width_graphemes(),
                    "{controlled:?}"
                );
            }
        }
    }
}

pub fn prompt(args: Properties, target: Target) {
    let context = Context::new(args, target);
    let stdout = io::stdout();
    let mut handle = stdout.lock();

    write!(handle, "{}", get_prompt(&context)).unwrap();
}

fn resolve_ai_statusline_profile(
    root_config: &crate::configs::StarshipRootConfig,
    provider_profile: &str,
    explicit_profile: Option<String>,
) -> String {
    explicit_profile.unwrap_or_else(|| {
        if root_config.profiles.contains_key(provider_profile) {
            provider_profile.to_string()
        } else {
            "ai-statusline".to_string()
        }
    })
}

pub fn prompt_with_ai_statusline(
    args: Properties,
    provider_profile: &str,
    explicit_profile: Option<String>,
) {
    let ai_data = serde_json::from_reader(io::stdin())
        .inspect_err(|e| log::error!("Failed to read AI statusline JSON from stdin: {e}"))
        .unwrap_or_default();

    let mut context = Context::new(args, Target::Main).with_ai_statusline_data(ai_data);
    let profile =
        resolve_ai_statusline_profile(&context.root_config, provider_profile, explicit_profile);
    context.target = Target::Profile(profile);
    context.shell = Shell::Unknown;
    let stdout = io::stdout();
    let mut handle = stdout.lock();

    write!(handle, "{}", get_prompt(&context)).unwrap();
}

/// Shown in place of a prompt by a terminal that cannot draw one.
pub(crate) const DUMB_TERMINAL_PROMPT: &str = "Starship disabled due to TERM=dumb > ";

/// Whether the terminal is too limited for a prompt, which is also logged.
pub(crate) fn is_dumb_terminal(context: &Context) -> bool {
    let dumb = context.get_env("TERM").is_some_and(|term| term == "dumb");
    if dumb {
        log::error!("Under a 'dumb' terminal (TERM=dumb).");
    }
    dumb
}

pub fn get_prompt(context: &Context) -> String {
    if is_dumb_terminal(context) {
        return DUMB_TERMINAL_PROMPT.to_owned();
    }

    let (formatter, modules) = load_formatter_and_modules(context, &context.target);

    let selected = formatter.get_variables();
    let plan = Plan::new(context, &selected, &modules);
    let mut rendered = plan.render(|name| modules::handle(name, context));
    compose(context, &context.target, formatter, |variable| {
        rendered[plan.range(variable)]
            .iter_mut()
            .filter_map(Option::take)
            .flat_map(|module| module.segments)
            .collect()
    })
}

/// The prompt a shell prints for `target`: `formatter`, with the segments of
/// each of its variables.
pub(crate) fn compose(
    context: &Context,
    target: &Target,
    formatter: StringFormatter,
    mut segments: impl FnMut(&str) -> Vec<Segment>,
) -> String {
    let mut buf = String::new();

    // A workaround for a fish bug (see #739,#279). Applying it to all shells
    // breaks things (see #808,#824,#834). Should only be printed in fish.
    if Shell::Fish == context.shell && *target == Target::Main {
        buf.push_str("\x1b[J"); // An ASCII control code to clear screen
    }

    let segments = formatter
        .map_variables_to_segments(|variable| Some(Ok(segments(variable))))
        .parse(None, Some(context))
        .expect("Unexpected error returned in root format variables");
    let painted = Painted::new(&segments, Some(context.width));

    if context.root_config.add_newline && *target != Target::Continuation {
        // continuation prompts normally do not include newlines, but they can
        writeln!(buf).unwrap();
    }
    // Painting collapses redundant ANSI color sequences, so apply it before modifying the ANSI
    // color sequences for this specific shell
    let shell_wrapped_output =
        wrap_colorseq_for_shell(painted.escaped_for(context.shell), context.shell);
    write!(buf, "{shell_wrapped_output}").unwrap();

    if *target == Target::Right {
        // right prompts generally do not allow newlines
        buf = buf.replace('\n', "");
    }

    // escape \n and ! characters for tcsh
    if context.shell == Shell::Tcsh {
        buf = buf.replace('!', "\\!");
        // space is required before newline
        buf = buf.replace('\n', " \\n");
    }

    buf
}

pub fn module(module_name: &str, args: Properties) {
    let context = Context::new(args, Target::Main);
    let module = get_module(module_name, &context).unwrap_or_default();
    print!("{module}");
}

pub fn get_module(module_name: &str, context: &Context) -> Option<String> {
    let _caller = parallel::WORKERS.enter_render();
    modules::handle(module_name, context)
        .map(|module| Painted::new(&module.segments, None).escaped_for(context.shell))
}

pub fn timings(args: Properties) {
    let context = Context::new(args, Target::Main);

    struct ModuleTiming {
        name: String,
        name_len: usize,
        value: String,
        duration: Duration,
        duration_len: usize,
    }

    let mut modules = compute_modules(&context)
        .iter()
        .filter(|module| !module.is_empty() || module.duration.as_millis() > 0)
        .map(|module| ModuleTiming {
            name: String::from(module.get_name().as_str()),
            name_len: module.get_name().width_graphemes(),
            value: module.to_string().replace('\n', "\\n"),
            duration: module.duration,
            duration_len: format_duration(&module.duration).width_graphemes(),
        })
        .collect::<Vec<ModuleTiming>>();

    modules.sort_by_key(|m| std::cmp::Reverse(m.duration));

    let max_name_width = modules.iter().map(|i| i.name_len).max().unwrap_or(0);
    let max_duration_width = modules.iter().map(|i| i.duration_len).max().unwrap_or(0);

    println!("\n Here are the timings of modules in your prompt (>=1ms or output):");

    // for now we do not expect a wrap around at the end... famous last words
    // Overall a line looks like this: " {module name}  -  {duration}  -  "{module value}"".
    for timing in &modules {
        println!(
            " {}{}  -  {}{}  -   \"{}\"",
            timing.name,
            " ".repeat(max_name_width - (timing.name_len)),
            " ".repeat(max_duration_width - (timing.duration_len)),
            format_duration(&timing.duration),
            timing.value
        );
    }
}

pub fn explain(args: Properties) {
    let context = Context::new(args, Target::Main);

    struct ModuleInfo {
        value: String,
        value_len: usize,
        desc: String,
        duration: String,
    }

    static DONT_PRINT: &[&str] = &["line_break"];

    let modules = compute_modules(&context)
        .into_iter()
        .filter(|module| !DONT_PRINT.contains(&module.get_name().as_str()))
        // this contains empty modules which should not print
        .filter(|module| !module.is_empty())
        .map(|module| {
            let value = module.get_segments().join("");
            ModuleInfo {
                value: module.to_string(),
                value_len: value.width_graphemes()
                    + format_duration(&module.duration).width_graphemes(),
                desc: module.get_description().clone(),
                duration: format_duration(&module.duration),
            }
        })
        .collect::<Vec<ModuleInfo>>();

    let max_module_width = modules.iter().map(|i| i.value_len).max().unwrap_or(0);

    // In addition to the module width itself there are also 11 padding characters in each line.
    // Overall a line looks like this: " "{module value}" ({xxxms})  -  {description}".
    const PADDING_WIDTH: usize = 11;

    let desc_width = terminal_size()
        .map(|(w, _)| w.0 as usize)
        // Add padding length to module length to avoid text overflow. This line also assures desc_width >= 0.
        .map(|width| width - std::cmp::min(width, max_module_width + PADDING_WIDTH));

    println!("\n Here's a breakdown of your prompt:");
    for info in modules {
        if let Some(desc_width) = desc_width {
            // Custom Textwrapping!
            let mut current_pos = 0;
            let mut escaping = false;
            // Print info
            print!(
                " \"{}\" ({}){}  -  ",
                info.value,
                info.duration,
                " ".repeat(max_module_width - (info.value_len))
            );
            for g in info.desc.graphemes(true) {
                // Handle ANSI escape sequences
                if g == "\x1B" {
                    escaping = true;
                }
                if escaping {
                    print!("{g}");
                    escaping = !(("a"..="z").contains(&g) || ("A"..="Z").contains(&g));
                    continue;
                }

                // Handle normal wrapping
                current_pos += Grapheme(g).width();
                // Wrap when hitting max width or newline
                if g == "\n" || current_pos > desc_width {
                    // trim spaces on linebreak
                    if g == " " && desc_width > 1 {
                        continue;
                    }

                    print!("\n{}", " ".repeat(max_module_width + PADDING_WIDTH));
                    if g == "\n" {
                        current_pos = 0;
                        continue;
                    }

                    current_pos = 1;
                }
                print!("{g}");
            }
            println!();
        } else {
            println!(
                " {}{}  -  {}",
                info.value,
                " ".repeat(max_module_width - info.value_len),
                info.desc,
            );
        }
    }
}

fn compute_modules<'a>(context: &'a Context) -> Vec<Module<'a>> {
    let (_, modules) = load_formatter_and_modules(context, &context.target);
    Plan::new(context, &modules, &modules)
        .render(|name| modules::handle(name, context))
        .into_iter()
        .flatten()
        .collect()
}

/// Each distinct format variable owns a contiguous range of module results.
/// Explicit names on either side take precedence over group expansions.
pub(crate) struct Plan<'a> {
    pub(crate) names: Vec<Cow<'a, str>>,
    ranges: BTreeMap<&'a str, Range<usize>>,
}

impl<'a> Plan<'a> {
    pub(crate) fn new(
        context: &Context,
        selected: &'a BTreeSet<String>,
        explicit: &BTreeSet<String>,
    ) -> Self {
        let mut plan = Self {
            names: Vec::with_capacity(selected.len()),
            ranges: BTreeMap::new(),
        };
        for variable in selected {
            let start = plan.names.len();
            if variable == "all" {
                for &name in PROMPT_ORDER {
                    if !explicit.contains(name) {
                        plan.expand(name, context, explicit);
                    }
                }
            } else if variable != "custom" || !context.is_module_disabled_in_config("custom") {
                plan.expand(variable, context, explicit);
            }
            plan.ranges.insert(variable, start..plan.names.len());
        }
        plan
    }

    fn expand(&mut self, name: &'a str, context: &Context, explicit: &BTreeSet<String>) {
        if matches!(name, "custom" | "env_var") {
            if let Some(table) = context
                .config
                .get_config(&[name])
                .and_then(toml::Value::as_table)
            {
                for (key, value) in table {
                    if !value.is_table()
                        || value.get("disabled").and_then(toml::Value::as_bool) == Some(true)
                    {
                        continue;
                    }
                    let child = format!("{name}.{key}");
                    if !explicit.contains(&child) {
                        self.names.push(child.into());
                    }
                }
            }
        } else if name.starts_with("custom.") || name.starts_with("env_var.") {
            // Named modules check their own nested configuration.
            self.names.push(name.into());
        } else if modules::is_builtin(name) {
            if !context.is_module_disabled_in_config(name) {
                self.names.push(name.into());
            }
        } else {
            log::debug!("Unknown prompt variable {name:?}");
        }
    }

    /// Where the results of the modules `variable` shows are, among those of
    /// every module.
    pub(crate) fn range(&self, variable: &str) -> Range<usize> {
        self.ranges[variable].clone()
    }

    fn render<T: Send>(&self, render: impl Fn(&str) -> Option<T> + Sync) -> Vec<Option<T>> {
        let _caller = parallel::WORKERS.enter_render();
        parallel::WORKERS.map(&self.names, |name| isolated(name, || render(name)))
    }
}

/// Renders the module `name`, which shows nothing if it panics.
pub(crate) fn isolated<T>(name: &str, render: impl FnOnce() -> Option<T>) -> Option<T> {
    panic::catch_unwind(AssertUnwindSafe(render)).unwrap_or_else(|_| {
        log::error!("The {name} module panicked while rendering");
        None
    })
}

pub fn format_duration(duration: &Duration) -> String {
    let milis = duration.as_millis();
    if milis == 0 {
        "<1ms".to_string()
    } else {
        format!("{milis:?}ms")
    }
}

/// Load the formatter of `target` (ie left prompt or right prompt) and the
/// list of all modules used in a format string
pub(crate) fn load_formatter_and_modules<'a>(
    context: &'a Context,
    target: &Target,
) -> (StringFormatter<'a>, BTreeSet<String>) {
    let config = &context.root_config;

    if *target == Target::Continuation {
        let cf = &config.continuation_prompt;
        let formatter = StringFormatter::new(cf);
        return match formatter {
            Ok(f) => {
                let modules = f.get_variables().into_iter().collect();
                (f, modules)
            }
            Err(e) => {
                log::error!("Error parsing continuation prompt: {e}");
                (StringFormatter::raw(">"), BTreeSet::new())
            }
        };
    }

    let (left_format_str, right_format_str): (&str, &str) = match target {
        Target::Main | Target::Right => (&config.format, &config.right_format),
        Target::Profile(name) => {
            if let Some(lf) = config.get_profile(name) {
                (lf, "")
            } else {
                log::error!("Profile {name:?} not found");
                return (StringFormatter::raw(">"), BTreeSet::new());
            }
        }
        Target::Continuation => unreachable!("Continuation prompt should have been handled above"),
    };

    let lf = StringFormatter::new(left_format_str);
    let rf = StringFormatter::new(right_format_str);

    if let Err(ref e) = lf {
        let name = if let Target::Profile(profile_name) = target {
            format!("profile.{profile_name}")
        } else {
            "format".to_string()
        };
        log::error!("Error parsing {name:?}: {e}");
    }

    if let Err(ref e) = rf {
        log::error!("Error parsing right_format: {e}");
    }

    let modules = [&lf, &rf]
        .into_iter()
        .flatten()
        .flat_map(VariableHolder::get_variables)
        .collect();

    let main_formatter = match target {
        Target::Main | Target::Profile(_) => lf,
        Target::Right => rf,
        Target::Continuation => unreachable!("Continuation prompt should have been handled above"),
    };

    (
        main_formatter.unwrap_or_else(|_| StringFormatter::raw(">")),
        modules,
    )
}

#[cfg(feature = "config-schema")]
pub fn print_schema() {
    let schema = schemars::schema_for!(crate::configs::FullConfig);
    println!("{}", serde_json::to_string_pretty(&schema).unwrap());
}

#[derive(Clone, Debug)]
pub struct Preset(pub &'static str);

impl ValueEnum for Preset {
    fn value_variants<'a>() -> &'a [Self] {
        shadow::get_preset_list()
    }

    fn to_possible_value(&self) -> Option<PossibleValue> {
        Some(PossibleValue::new(self.0))
    }
}

pub fn preset_command(name: Option<Preset>, output: Option<PathBuf>, force: bool, list: bool) {
    if list {
        println!("{}", preset_list());
        return;
    }
    let variant = name.expect("name argument must be specified");
    let content = shadow::get_preset_content(variant.0);
    if let Some(output) = output {
        if let Err(e) = crate::utils::write_file_atomic(&output, content, force) {
            eprintln!("Error writing preset to {output:?}: {e}");
            std::process::exit(1);
        }
    } else if let Err(err) = std::io::stdout().write_all(content.as_bytes()) {
        eprintln!("Error writing preset to stdout: {err}");
        std::process::exit(1);
    }
}

fn preset_list() -> String {
    Preset::value_variants()
        .iter()
        .fold(String::new(), |mut output, b| {
            let _ = writeln!(output, "{}", b.0);
            output
        })
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::test::default_context;
    use crate::utils;

    const NULL_DEVICE: &str = if cfg!(windows) { "NUL" } else { "/dev/null" };

    #[test]
    fn a_dumb_terminal_gets_the_standard_fallback() {
        let mut context = default_context();
        context.env.insert("TERM", "dumb".to_owned());

        assert_eq!(
            "Starship disabled due to TERM=dumb > ",
            get_prompt(&context)
        );
    }

    #[test]
    fn a_panic_only_suppresses_its_own_module() {
        let context = default_context().set_config(toml::toml! {
            format = "$status$character$jobs$character"
            right_format = "$jobs"
        });
        let (_, names) = load_formatter_and_modules(&context, &context.target);
        let results = Plan::new(&context, &names, &names).render(|name| match name {
            "jobs" => {
                let sum = parallel::WORKERS.sum::<_, usize>(&[1, 2], |batch| {
                    assert!(!batch.contains(&2), "broken batch");
                    batch.iter().sum()
                });
                Some(sum.to_string())
            }
            other => Some(other.to_owned()),
        });
        assert_eq!(
            results,
            [Some("character".into()), None, Some("status".into())]
        );
    }

    #[test]
    fn both_prompts_share_exclusions_and_diagnostics() {
        let mut context = default_context().set_config(toml::toml! {
            add_newline = false
            format = "$env_var$character$character"
            right_format = "${env_var.B}$character"
            [character]
            format = ">"
            [env_var]
            disabled = true
            [env_var.B]
            format = "$env_value"
            [env_var.A]
            format = "$env_value"
            [env_var.C]
            disabled = true
        });
        context.env.insert("A", "a".into());
        context.env.insert("B", "b".into());
        assert_eq!(get_prompt(&context), "a>>");
        let modules = compute_modules(&context);
        let names: Vec<_> = modules.iter().map(|m| m.get_name().as_str()).collect();
        assert_eq!(names, ["character", "env_var.A", "env_var.B"]);
        context.target = Target::Right;
        assert_eq!(get_prompt(&context), "b>");
    }

    #[test]
    fn an_invalid_main_format_keeps_right_prompt_diagnostics() {
        let context = default_context().set_config(toml::toml! {
            add_newline = false
            format = "["
            right_format = "$character"
            [character]
            format = ">"
        });
        assert_eq!(get_prompt(&context), ">");
        let modules = compute_modules(&context);
        assert_eq!(modules.len(), 1);
        assert_eq!(modules[0].get_name(), "character");
    }

    #[test]
    fn main_prompt() {
        let mut context = default_context().set_config(toml::toml! {
                add_newline=false
                format="$character"
                [character]
                format=">\n>"
        });
        context.target = Target::Main;

        let expected = String::from(">\n>");
        let actual = get_prompt(&context);
        assert_eq!(expected, actual);
    }

    #[test]
    fn right_prompt() {
        let mut context = default_context().set_config(toml::toml! {
                right_format="$character"
                [character]
                format=">\n>"
        });
        context.target = Target::Right;

        let expected = String::from(">>"); // should strip new lines
        let actual = get_prompt(&context);
        assert_eq!(expected, actual);
    }

    #[test]
    fn prompt_with_all() -> io::Result<()> {
        let mut context = default_context().set_config(toml::toml! {
                add_newline = false
                right_format= "$directory$line_break"
                format="$all"
                [character]
                format=">"
        });
        context.env.insert("HOME", NULL_DEVICE.to_string());
        let dir = tempfile::tempdir().unwrap();
        context.current_dir = dir.path().to_path_buf();

        let expected = String::from(">");
        let actual = get_prompt(&context);
        assert_eq!(expected, actual);
        dir.close()
    }

    #[test]
    fn rprompt_with_all() -> io::Result<()> {
        let mut context = default_context().set_config(toml::toml! {
            format= "$directory$line_break"
            right_format="$all"
            [character]
            format=">"
        });
        context.env.insert("HOME", NULL_DEVICE.to_string());
        let dir = tempfile::tempdir().unwrap();
        context.current_dir = dir.path().to_path_buf();

        context.target = Target::Right;

        let expected = String::from(">");
        let actual = get_prompt(&context);
        assert_eq!(expected, actual);
        dir.close()
    }

    #[test]
    fn a_fill_measures_text_as_displayed_rather_than_as_escaped() {
        let mut context = default_context().set_config(toml::toml! {
            add_newline = false
            format = "100%$fill|"
            [fill]
            style = ""
        });
        context.shell = Shell::Zsh;
        context.width = 10;

        assert_eq!("100%%.....|", get_prompt(&context));
    }

    #[test]
    fn custom_prompt() {
        let mut context = default_context().set_config(toml::toml! {
            add_newline = false
            [profiles]
            test="0_0$character"
            [character]
            format=">>"
        });
        context.target = Target::Profile("test".to_string());

        let expected = String::from("0_0>>");
        let actual = get_prompt(&context);
        assert_eq!(expected, actual);
    }

    #[test]
    fn custom_prompt_fallback() {
        let mut context = default_context().set_config(toml::toml! {
                add_newline=false
                [profiles]
                test="0_0$character"
                [character]
                format=">>"
        });
        context.target = Target::Profile("wrong_prompt".to_string());

        let expected = String::from(">");
        let actual = get_prompt(&context);
        assert_eq!(expected, actual);
    }

    #[test]
    fn continuation_prompt() {
        let mut context = default_context().set_config(toml::toml! {
                continuation_prompt="><>"
        });
        context.target = Target::Continuation;

        let expected = String::from("><>");
        let actual = get_prompt(&context);
        assert_eq!(expected, actual);
    }

    #[test]
    fn preset_list_returns_one_or_more_items() {
        assert!(preset_list().lines().count() > 0);
    }

    #[test]
    fn preset_command_does_not_panic_on_correct_inputs() {
        preset_command(None, None, false, true);
        for v in Preset::value_variants() {
            preset_command(Some(v.clone()), None, false, false);
        }
    }

    #[test]
    fn preset_command_output_to_file() -> std::io::Result<()> {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("preset.toml");
        preset_command(
            Some(Preset("nerd-font-symbols")),
            Some(path.clone()),
            false,
            false,
        );

        let actual = utils::read_file(&path)?;
        let expected = include_str!("../docs/public/presets/toml/nerd-font-symbols.toml");
        assert_eq!(actual, expected);
        dir.close()
    }

    #[test]
    fn preset_command_output_existing_file_force() -> io::Result<()> {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("preset.toml");
        utils::write_file(&path, "existing content")?;

        preset_command(
            Some(Preset("nerd-font-symbols")),
            Some(path.clone()),
            true,
            false,
        );

        let actual = utils::read_file(&path).unwrap();
        let expected = include_str!("../docs/public/presets/toml/nerd-font-symbols.toml");
        assert_eq!(actual, expected);
        dir.close()
    }

    #[test]
    #[cfg(feature = "config-schema")]
    fn print_schema_does_not_panic() {
        print_schema();
    }

    #[test]
    fn a_disabled_custom_group_does_not_hide_an_explicit_child() {
        let mut context = default_context().set_config(toml::toml! {
            format = "$custom${custom.a}"
            [custom]
            disabled = true
            [custom.a]
            when = true
            format = "a"
            [custom.b]
            when = true
            format = "b"
        });
        context.current_dir = context.root_dir.path().to_owned();
        let (_, names) = load_formatter_and_modules(&context, &context.target);
        assert_eq!(Plan::new(&context, &names, &names).names, ["custom.a"]);
        assert_eq!(get_prompt(&context), "\na");
    }

    #[test]
    fn custom_expands() -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;
        let mut context = default_context().set_config(toml::toml! {
                format="$custom"
                [custom.a]
                when=true
                format="a"
                [custom.b]
                when=true
                format="b"
        });
        context.current_dir = dir.path().to_path_buf();

        let expected = String::from("\nab");
        let actual = get_prompt(&context);
        assert_eq!(expected, actual);
        dir.close()
    }

    #[test]
    fn env_expands() {
        let mut context = default_context().set_config(toml::toml! {
                format="$env_var"
                [env_var.b]
                format="$env_value"
                [env_var.c]
                format="$env_value"
        });
        context.env.insert("b", "b".to_string());
        context.env.insert("c", "c".to_string());

        let expected = String::from("\nbc");
        let actual = get_prompt(&context);
        assert_eq!(expected, actual);
    }

    #[test]
    fn env_legacy_config_is_ignored() {
        let mut context = default_context().set_config(toml::toml! {
                format="$env_var"
                [env_var]
                format="$env_value"
                variable = "legacy"
                [env_var.a]
                format="$env_value"
        });
        context.env.insert("legacy", "legacy".to_string());
        context.env.insert("a", "a".to_string());

        let (_, names) = load_formatter_and_modules(&context, &context.target);
        assert_eq!(Plan::new(&context, &names, &names).names, ["env_var.a"]);

        let expected = String::from("\na");
        let actual = get_prompt(&context);
        assert_eq!(expected, actual);
    }

    #[test]
    fn env_expands_when_disabled() {
        let mut context = default_context().set_config(toml::toml! {
                format="$env_var"
                [env_var]
                disabled=true
                format="$env_value"
                variable = "a"
                [env_var.b]
                format="$env_value"
                [env_var.c]
                disabled=true
                format="$env_value"
        });
        context.env.insert("a", "a".to_string());
        context.env.insert("b", "b".to_string());
        context.env.insert("c", "c".to_string());

        let expected = String::from("\nb");
        let actual = get_prompt(&context);
        assert_eq!(expected, actual);
    }

    #[test]
    fn custom_mixed() -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;
        let mut context = default_context().set_config(toml::toml! {
                format="${custom.c}$custom${custom.b}"
                [custom.a]
                when=true
                format="a"
                [custom.b]
                when=true
                format="b"
                [custom.c]
                when=true
                format="c"
        });
        context.current_dir = dir.path().to_path_buf();

        let expected = String::from("\ncab");
        let actual = get_prompt(&context);
        assert_eq!(expected, actual);
        dir.close()
    }

    #[test]
    fn env_mixed() {
        let mut context = default_context().set_config(toml::toml! {
                format="${env_var.c}$env_var${env_var.b}"
                [env_var.a]
                format="$env_value"
                [env_var.b]
                format="$env_value"
                [env_var.c]
                format="$env_value"
        });
        context.env.insert("a", "a".to_string());
        context.env.insert("b", "b".to_string());
        context.env.insert("c", "c".to_string());

        let expected = String::from("\ncab");
        let actual = get_prompt(&context);
        assert_eq!(expected, actual);
    }

    #[test]
    fn custom_subset() -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;
        let mut context = default_context().set_config(toml::toml! {
                format="${custom.b}"
                [custom.a]
                when=true
                format="a"
                [custom.b]
                when=true
                format="b"
        });
        context.current_dir = dir.path().to_path_buf();

        let expected = String::from("\nb");
        let actual = get_prompt(&context);
        assert_eq!(expected, actual);
        dir.close()
    }

    #[test]
    fn custom_missing() -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;
        let mut context = default_context().set_config(toml::toml! {
                format="${custom.b}"
                [custom.a]
                when=true
                format="a"
        });
        context.current_dir = dir.path().to_path_buf();

        let expected = String::from("\n");
        let actual = get_prompt(&context);
        assert_eq!(expected, actual);
        dir.close()
    }

    #[test]
    fn test_prefer_user_profile() {
        let mut context = default_context().set_config(toml::toml! {
            add_newline = false
            [profiles]
            ai-statusline = "user profile"
        });
        context.target = Target::Profile("ai-statusline".to_string());

        let expected = "user profile";
        let actual = get_prompt(&context);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_builtin_ai_statusline_profile_with_user_config() {
        let mut context = default_context().set_config(toml::toml! {
            add_newline = false
        });
        context.ai_statusline_data = Some(Box::new(crate::utils::statusline::AiStatuslineData {
            model: crate::utils::statusline::ModelInfo {
                id: "claude-sonnet-4-5".to_string(),
                display_name: "Sonnet 4.5".to_string(),
                effort: None,
            },
            ..Default::default()
        }));
        context.target = Target::Profile("ai-statusline".to_string());

        let actual = get_prompt(&context);
        assert!(
            actual.contains("Sonnet 4.5"),
            "expected built-in ai-statusline profile to render model, got: {actual:?}"
        );
    }

    #[test]
    fn test_resolve_ai_statusline_profile_precedence() {
        let context = default_context().set_config(toml::toml! {
            [profiles]
            copilot = "copilot profile"
            ai-statusline = "shared ai profile"
        });

        // Explicit --profile always wins
        assert_eq!(
            resolve_ai_statusline_profile(
                &context.root_config,
                "copilot",
                Some("custom".to_string())
            ),
            "custom"
        );

        // Provider-specific user profile is preferred over ai-statusline
        assert_eq!(
            resolve_ai_statusline_profile(&context.root_config, "copilot", None),
            "copilot"
        );

        // Falls back to ai-statusline when no provider-specific profile is configured
        assert_eq!(
            resolve_ai_statusline_profile(&context.root_config, "antigravity", None),
            "ai-statusline"
        );
    }
}
