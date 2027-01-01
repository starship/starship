//! Stream the main and right prompts.
//!
//! A shell reads `main\0right\0` each time the prompts change, until the
//! stream ends.

use std::collections::BTreeSet;
use std::io::{self, Write};

use crate::context::{Context, Properties, Target};
use crate::formatter::StringFormatter;
use crate::modules;
use crate::parallel::WORKERS;
use crate::print::{self, DUMB_TERMINAL_PROMPT, Plan};
use crate::segment::Segment;

/// The main prompt and the right one.
type Prompts = [String; 2];

/// Streams both prompts to standard output.
pub fn stream(properties: Properties) -> ! {
    let context = Context::new(properties, Target::Main);
    if let Err(error) = run(&context, &mut io::stdout().lock()) {
        log::error!("Unable to stream the prompt: {error}");
    }
    std::process::exit(0)
}

/// Streams the prompts of `context` to `output`.
fn run(context: &Context, output: &mut impl Write) -> io::Result<()> {
    if print::is_dumb_terminal(context) {
        return draw(
            output,
            &[DUMB_TERMINAL_PROMPT, DUMB_TERMINAL_PROMPT].map(str::to_owned),
        );
    }

    let formats = Formats::new(context);
    let layout = formats.plan(context);
    let _caller = WORKERS.enter_render();
    let shown = WORKERS.map(&layout.plan.names, |name| {
        print::isolated(name, || modules::handle(name, context))
            .map_or_else(Vec::new, |module| module.segments)
    });
    draw(output, &layout.compose(&shown))
}

fn draw(output: &mut impl Write, prompts: &Prompts) -> io::Result<()> {
    output.write_all(encode(prompts).as_bytes())?;
    output.flush()
}

/// The formats of both prompts, and every module either names.
struct Formats<'a> {
    prompts: [(Target, StringFormatter<'a>); 2],
    modules: BTreeSet<String>,
}

impl<'a> Formats<'a> {
    fn new(context: &'a Context) -> Self {
        // Either side loads the modules of both.
        let (main, modules) = print::load_formatter_and_modules(context, &Target::Main);
        let (right, _) = print::load_formatter_and_modules(context, &Target::Right);
        Self {
            prompts: [(Target::Main, main), (Target::Right, right)],
            modules,
        }
    }

    fn plan(&'a self, context: &'a Context<'a>) -> Layout<'a> {
        Layout {
            context,
            formats: self,
            plan: Plan::new(context, &self.modules, &self.modules),
        }
    }
}

/// Both prompts, planned so that a module they share renders once.
struct Layout<'a> {
    context: &'a Context<'a>,
    formats: &'a Formats<'a>,
    plan: Plan<'a>,
}

impl Layout<'_> {
    /// The prompts, given what each module shows.
    fn compose(&self, shown: &[Vec<Segment>]) -> Prompts {
        self.formats.prompts.each_ref().map(|(target, formatter)| {
            print::compose(self.context, target, formatter.clone(), |variable| {
                shown[self.plan.range(variable)].concat()
            })
        })
    }
}

/// `prompts` as a shell reads them, each followed by a NUL. A NUL within one,
/// which a terminal would not show, is left out.
fn encode(prompts: &Prompts) -> String {
    prompts
        .iter()
        .flat_map(|prompt| prompt.split('\0').chain(["\0"]))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::Shell;
    use crate::test::default_context;
    use proptest::prelude::*;

    fn context(configuration: toml::Table) -> Context<'static> {
        let mut context = default_context().set_config(configuration);
        context.width = 20;
        context
    }

    proptest! {
        /// Prompts arrive as they were drawn, but for any NUL within them.
        #[test]
        fn prompts_survive_encoding_but_for_nuls(
            main in prop_oneof![any::<String>(), "[\\x00-\\x7f]{0,80}"],
            right in prop_oneof![any::<String>(), "[\\x00-\\x7f]{0,80}"],
        ) {
            prop_assert_eq!(
                vec![[main.replace('\0', ""), right.replace('\0', "")]],
                read_prompts(encode(&[main, right]).as_bytes())
            );
        }
    }

    /// The prompts drawn as `bytes`, in order.
    fn read_prompts(bytes: &[u8]) -> Vec<Prompts> {
        let fields: Vec<String> = std::str::from_utf8(bytes)
            .expect("prompts are text")
            .split_terminator('\0')
            .map(str::to_owned)
            .collect();
        assert_eq!(0, fields.len() % 2, "prompts come in pairs: {fields:?}");
        fields
            .chunks(2)
            .map(|pair| pair.to_vec().try_into().expect("a pair"))
            .collect()
    }

    #[test]
    fn a_dumb_terminal_gets_the_standard_fallback() {
        let mut context = context(toml::toml! { format = "$time" });
        context.env.insert("TERM", "dumb".to_owned());
        let mut output = Vec::new();
        run(&context, &mut output).unwrap();

        assert_eq!(DUMB_TERMINAL_PROMPT, print::get_prompt(&context));
        assert_eq!(
            vec![[DUMB_TERMINAL_PROMPT, DUMB_TERMINAL_PROMPT].map(str::to_owned)],
            read_prompts(&output)
        );
    }

    #[test]
    fn a_stream_ends_on_the_prompts_starship_prints() {
        let directory = tempfile::tempdir().unwrap();
        let configuration = toml::toml! {
            format = "[$directory](bold)${custom.slow}$fill${custom.raw}$line_break$status$character"
            right_format = "${custom.slow}[$jobs](red)"
            // Commands on a busy machine can take longer than the default.
            command_timeout = 10_000
            [directory]
            format = "$path "
            [custom.slow]
            command = "echo '50% $HOME `tick`'"
            when = true
            format = "[$output](cyan) "
            [custom.raw]
            command = "echo '%~'"
            when = true
            unsafe_no_escape = true
            [status]
            disabled = false
        };
        for shell in [
            Shell::Zsh,
            Shell::Bash,
            Shell::Fish,
            Shell::Tcsh,
            Shell::Xonsh,
            Shell::Unknown,
        ] {
            let context_for = |target| {
                let mut context = context(configuration.clone());
                context.shell = shell;
                context.target = target;
                context.current_dir = directory.path().to_path_buf();
                context.properties.status_code = Some("1".to_owned());
                context.properties.jobs = 2;
                context
            };
            let mut output = Vec::new();
            run(&context_for(Target::Main), &mut output).unwrap();

            let mut drawn = read_prompts(&output);
            assert_eq!(
                Some([
                    print::get_prompt(&context_for(Target::Main)),
                    print::get_prompt(&context_for(Target::Right))
                ]),
                drawn.pop(),
                "under {shell:?}"
            );
        }
    }
}
