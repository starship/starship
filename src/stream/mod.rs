//! Stream the main and right prompts as their modules render.
//!
//! A shell reads `main\0right\0` each time the prompts change, until the
//! stream ends: once nothing will change them again, or the moment the shell
//! stops reading. Modules render on the shared workers, from a thread the
//! stream never waits for: it ends the process instead.

mod bus;
mod process;

use std::collections::BTreeSet;
use std::io::{self, Write};
use std::sync::mpsc::{self, Receiver};
use std::thread::{self, Scope};
use std::time::{Duration, Instant};

use crate::context::{Context, Properties, Target};
use crate::formatter::StringFormatter;
use crate::modules;
use crate::parallel::WORKERS;
use crate::print::{self, DUMB_TERMINAL_PROMPT, Plan};
use crate::segment::Segment;

use bus::Bus;

/// The main prompt and the right one.
type Prompts = [String; 2];

/// Streams both prompts to standard output, redrawing them at most `redraws`
/// times after the first paint if that is limited.
pub fn stream(properties: Properties, redraws: Option<usize>) -> ! {
    process::start();
    let context = Context::new(properties, Target::Main);
    let mut output = ShellOutput {
        output: io::stdout().lock(),
        drawn: false,
    };
    run(&context, redraws, &mut output, process::end)
}

/// The shell reading this process. What is reported before the first paint
/// shows above the prompt; the rest goes to the log alone.
struct ShellOutput<W> {
    output: W,
    drawn: bool,
}

impl<W: Write> Sink for ShellOutput<W> {
    fn draw(&mut self, prompts: &Prompts) -> io::Result<()> {
        if !self.drawn {
            process::close_error_output();
            self.drawn = true;
        }
        self.output.draw(prompts)
    }
}

/// Streams the prompts of `context` to `output`, then hands how that went to
/// `end` while modules may still render: a process exits, a test waits.
fn run<T>(
    context: &Context,
    redraws: Option<usize>,
    output: &mut impl Sink,
    end: impl FnOnce(io::Result<()>) -> T,
) -> T {
    if print::is_dumb_terminal(context) {
        return end(output.draw(&[DUMB_TERMINAL_PROMPT, DUMB_TERMINAL_PROMPT].map(str::to_owned)));
    }

    let formats = Formats::new(context);
    let layout = formats.plan(context);
    let (sender, receiver) = mpsc::channel();
    let render = |position: usize| {
        let name = &*layout.plan.names[position];
        let segments = print::isolated(name, || modules::handle(name, context))
            .map_or_else(Vec::new, |module| module.segments);
        // The stream may have ended without it.
        let _ = sender.send(Rendered { position, segments });
    };
    let mut session = Session::new(&layout, redraws, Instant::now());
    thread::scope(|scope| {
        let mut workers = Workers {
            scope,
            render: &render,
            receiver,
        };
        end(session.run(&mut workers, output))
    })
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
    /// The prompts, showing what each module in `slots` does.
    fn compose(&self, slots: &[Slot]) -> Prompts {
        self.formats.prompts.each_ref().map(|(target, formatter)| {
            print::compose(self.context, target, formatter.clone(), |variable| {
                slots[self.plan.range(variable)]
                    .iter()
                    .flat_map(|slot| slot.shown.iter().cloned())
                    .collect()
            })
        })
    }
}

/// Where a stream draws its prompts.
trait Sink {
    /// Draws `prompts` in place of those drawn before.
    fn draw(&mut self, prompts: &Prompts) -> io::Result<()>;
}

impl<W: Write> Sink for W {
    fn draw(&mut self, prompts: &Prompts) -> io::Result<()> {
        self.write_all(encode(prompts).as_bytes())?;
        self.flush()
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

/// What a module shows, now that it has rendered.
struct Rendered {
    position: usize,
    segments: Vec<Segment>,
}

/// What renders modules for a stream: the workers, or a simulation of them.
trait Renderer {
    /// Starts rendering every module.
    fn start(&mut self, modules: usize);

    /// Waits until a module renders or `deadline`, returning when it stopped
    /// and what rendered by then, or nothing once the stream is to end.
    fn wait(
        &mut self,
        deadline: Option<Instant>,
    ) -> Option<(Instant, impl Iterator<Item = Rendered> + '_)>;
}

/// Renders modules on the workers every render shares.
struct Workers<'scope, 'environment, F> {
    scope: &'scope Scope<'scope, 'environment>,
    render: &'environment F,
    receiver: Receiver<Rendered>,
}

impl<F: Fn(usize) + Sync> Renderer for Workers<'_, '_, F> {
    fn start(&mut self, modules: usize) {
        let render = self.render;
        // This thread only waits, so the one mapping counts as the caller.
        let every = move || {
            let _caller = WORKERS.enter_render();
            let positions: Vec<usize> = (0..modules).collect();
            WORKERS.map(&positions, |&position| render(position));
        };
        if let Err(error) = thread::Builder::new().spawn_scoped(self.scope, every) {
            log::debug!("Rendering before drawing: {error}");
            every();
        }
    }

    fn wait(
        &mut self,
        deadline: Option<Instant>,
    ) -> Option<(Instant, impl Iterator<Item = Rendered> + '_)> {
        // The sender outlives every render, so neither finds it gone.
        let first = match deadline {
            Some(deadline) => self
                .receiver
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                .ok(),
            None => self.receiver.recv().ok(),
        };
        let rendered = first.into_iter().chain(self.receiver.try_iter());
        Some((Instant::now(), rendered))
    }
}

/// A module of the plan, as the stream shows it.
#[derive(Default)]
struct Slot {
    shown: Vec<Segment>,
    rendered: bool,
}

impl Slot {
    /// Shows `segments`, and returns whether that changes what it shows.
    fn land(&mut self, segments: Vec<Segment>) -> bool {
        self.rendered = true;
        let changed = self.shown != segments;
        self.shown = segments;
        changed
    }
}

struct Session<'a> {
    layout: &'a Layout<'a>,
    start: Instant,
    slots: Vec<Slot>,
    bus: Bus,
    /// The prompts last drawn, once any have been.
    drawn: Option<Prompts>,
    /// How many more times the shell can draw, if that is limited.
    draws: Option<usize>,
}

impl<'a> Session<'a> {
    fn new(layout: &'a Layout<'a>, redraws: Option<usize>, start: Instant) -> Self {
        let configuration = &layout.context.root_config.asynchronous;
        Self {
            layout,
            start,
            slots: layout.plan.names.iter().map(|_| Slot::default()).collect(),
            bus: Bus::new(start, Duration::from_millis(configuration.bus.fallback)),
            drawn: None,
            // The first paint, and each redraw.
            draws: redraws.map(|redraws| redraws.saturating_add(1)),
        }
    }

    fn run(&mut self, renderer: &mut impl Renderer, output: &mut impl Sink) -> io::Result<()> {
        renderer.start(self.slots.len());
        let mut now = self.start;
        loop {
            let departure = self.departure(now);
            if departure.is_some_and(|departure| departure <= now) {
                self.draw(output)?;
            }
            // Nothing is left to render, or to draw.
            if self.rendered() && self.bus.is_empty() {
                return Ok(());
            }
            let Some((then, rendered)) = renderer.wait(self.departure(now)) else {
                return Ok(());
            };
            now = then;
            for Rendered { position, segments } in rendered {
                if self.slots[position].land(segments) {
                    self.bus.board(now);
                }
            }
        }
    }

    /// When to draw, if there is anything to.
    fn departure(&self, now: Instant) -> Option<Instant> {
        // A shell that waits for every module does so however long it takes,
        // and the last draw of one that can draw only so often is complete.
        let whole = !self.layout.context.root_config.asynchronous.enabled || self.draws == Some(1);
        if whole && !self.rendered() {
            return None;
        }
        self.bus.departure(now, !self.rendered())
    }

    fn draw(&mut self, output: &mut impl Sink) -> io::Result<()> {
        self.bus.leave();
        let prompts = self.layout.compose(&self.slots);
        // Modules can change without changing what they compose.
        if self.drawn.as_ref() != Some(&prompts) {
            output.draw(&prompts)?;
            self.drawn = Some(prompts);
            self.draws = self.draws.map(|draws| draws.saturating_sub(1));
        }
        Ok(())
    }

    /// Whether every module has rendered.
    fn rendered(&self) -> bool {
        self.slots.iter().all(|slot| slot.rendered)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::Shell;
    use crate::test::default_context;
    use proptest::prelude::*;
    use std::cell::{Cell, RefCell};
    use std::convert::identity;

    fn milliseconds(milliseconds: u64) -> Duration {
        Duration::from_millis(milliseconds)
    }

    fn context(configuration: toml::Table) -> Context<'static> {
        let mut context = default_context().set_config(configuration);
        context.width = 20;
        context
    }

    /// What happened in a stream, in the order it happened, each at a time
    /// since the stream started.
    #[derive(Clone, Debug, PartialEq)]
    enum Event {
        /// A module, by position in the plan, started rendering.
        Started(Duration, usize),
        /// A module rendered, and shows this.
        Landed(Duration, usize, String),
        Drawn(Duration, Prompts),
    }

    /// A simulated clock, and what happened by it.
    struct World {
        start: Instant,
        now: Cell<Instant>,
        events: RefCell<Vec<Event>>,
    }

    impl World {
        fn since(&self) -> Duration {
            self.now.get() - self.start
        }

        fn log(&self, event: Event) {
            self.events.borrow_mut().push(event);
        }
    }

    /// Each module's renders, as how many milliseconds each takes and what it
    /// shows, in turn, over and over.
    type Script<'a> = &'a [(&'a str, &'a [(u64, &'a str)])];

    /// Modules rendering on the simulated clock, until a horizon.
    struct Simulation<'a> {
        world: &'a World,
        renders: Vec<std::iter::Cycle<std::slice::Iter<'a, (u64, &'a str)>>>,
        horizon: Instant,
        rendering: Vec<(Instant, usize, &'a str)>,
        /// How many times running the stream has waited for nothing.
        idle: usize,
        reached_horizon: bool,
    }

    impl Renderer for Simulation<'_> {
        fn start(&mut self, modules: usize) {
            for position in 0..modules {
                let &(took, text) = self.renders[position].next().expect("a render");
                self.world.log(Event::Started(self.world.since(), position));
                let lands = self.world.now.get() + milliseconds(took);
                self.rendering.push((lands, position, text));
            }
        }

        fn wait(
            &mut self,
            deadline: Option<Instant>,
        ) -> Option<(Instant, impl Iterator<Item = Rendered> + '_)> {
            let next = self
                .rendering
                .iter()
                .map(|&(lands, ..)| lands)
                .chain(deadline)
                .min()
                .expect("the stream waits for nothing at all");
            if next > self.horizon {
                self.reached_horizon = true;
                return None;
            }
            let now = next.max(self.world.now.get());
            let (landed, rendering) = self
                .rendering
                .drain(..)
                .partition::<Vec<_>, _>(|&(lands, ..)| lands <= now);
            self.rendering = rendering;
            self.idle = if landed.is_empty() && now == self.world.now.get() {
                self.idle + 1
            } else {
                0
            };
            assert!(self.idle < 3, "the stream spins without anything happening");
            self.world.now.set(now);
            let rendered = landed
                .into_iter()
                .map(|(_, position, text)| {
                    self.world
                        .log(Event::Landed(self.world.since(), position, text.to_owned()));
                    let segments = if text.is_empty() {
                        Vec::new()
                    } else {
                        Segment::from_text(None, text)
                    };
                    Rendered { position, segments }
                })
                .collect::<Vec<_>>();
            Some((now, rendered.into_iter()))
        }
    }

    impl Sink for &World {
        fn draw(&mut self, prompts: &Prompts) -> io::Result<()> {
            self.log(Event::Drawn(self.since(), prompts.clone()));
            Ok(())
        }
    }

    struct Settings {
        horizon: u64,
        redraws: Option<usize>,
    }

    impl Default for Settings {
        fn default() -> Self {
            Self {
                horizon: 60_000,
                redraws: None,
            }
        }
    }

    struct Simulated {
        events: Vec<Event>,
        /// The modules of the plan, by position.
        modules: Vec<String>,
        /// Whether the stream ended before the horizon.
        ended: bool,
    }

    impl Simulated {
        fn drawn(&self) -> impl Iterator<Item = (Duration, &Prompts)> {
            self.events.iter().filter_map(|event| match event {
                Event::Drawn(at, prompts) => Some((*at, prompts)),
                Event::Started(..) | Event::Landed(..) => None,
            })
        }
    }

    fn simulate_in(settings: Settings, context: &Context, script: Script) -> Simulated {
        let formats = Formats::new(context);
        let layout = formats.plan(context);
        let modules: Vec<String> = layout.plan.names.iter().map(ToString::to_string).collect();
        let start = Instant::now();
        let world = World {
            start,
            now: Cell::new(start),
            events: RefCell::new(Vec::new()),
        };
        let renders = modules
            .iter()
            .map(|module| {
                let (_, renders) = script
                    .iter()
                    .rfind(|(name, _)| name == module)
                    .unwrap_or_else(|| panic!("no script for {module}"));
                assert!(!renders.is_empty(), "an empty script for {module}");
                renders.iter().cycle()
            })
            .collect();
        let mut simulation = Simulation {
            world: &world,
            renders,
            horizon: start + milliseconds(settings.horizon),
            rendering: Vec::new(),
            idle: 0,
            reached_horizon: false,
        };
        let mut session = Session::new(&layout, settings.redraws, start);
        session.run(&mut simulation, &mut &world).unwrap();
        Simulated {
            events: world.events.take(),
            modules,
            ended: !simulation.reached_horizon,
        }
    }

    /// What generated modules show. Shared among them, so that modules can
    /// change what they show without changing what they compose.
    const OUTPUTS: [&str; 4] = ["", "a", "b", "ab"];

    /// Outputs that no two modules share, for tests that tell modules apart
    /// by what they show.
    const DISTINCT: [&str; 5] = ["a", "b", "c", "d", "e"];

    /// A render that takes longer than any span a stream plans with.
    const DAY_AND_A_MILLISECOND: u64 = 86_400_001;

    /// A module of a generated prompt.
    #[derive(Clone, Debug)]
    struct Module {
        /// Whether it is in the right prompt rather than the main one.
        right: bool,
        /// How long each render takes, in milliseconds, and what it shows,
        /// in turn.
        renders: Vec<(u64, &'static str)>,
    }

    /// A generated prompt, its configuration, and how long it is watched.
    #[derive(Clone, Debug)]
    struct Scenario {
        modules: Vec<Module>,
        fallback: u64,
        asynchronous: bool,
        redraws: Option<usize>,
        horizon: u64,
    }

    impl Scenario {
        /// A prompt of `modules`, under the default configuration but for
        /// `fallback`, watched until long after every module has rendered.
        fn plain(modules: Vec<Module>, fallback: u64) -> Self {
            let mut scenario = Self {
                modules,
                fallback,
                asynchronous: true,
                redraws: None,
                horizon: 0,
            };
            scenario.horizon = scenario.complete() + fallback + 1_000;
            scenario
        }

        fn name(index: usize) -> String {
            format!("custom.{index}")
        }

        fn context(&self) -> Context<'static> {
            let format = |right: bool| -> String {
                (0..self.modules.len())
                    .filter(|&index| self.modules[index].right == right)
                    .map(|index| format!("${{{}}}", Self::name(index)))
                    .collect()
            };
            let custom: toml::Table = self
                .modules
                .iter()
                .enumerate()
                .map(|(index, _)| {
                    let configuration = toml::toml! { command = "generated" };
                    (index.to_string(), configuration.into())
                })
                .collect();
            let enabled = self.asynchronous;
            let fallback = i64::try_from(self.fallback).unwrap();
            let mut configuration = toml::toml! {
                add_newline = false
                [async]
                enabled = enabled
                [async.bus]
                fallback = fallback
            };
            configuration.insert("format".into(), format(false).into());
            configuration.insert("right_format".into(), format(true).into());
            configuration.insert("custom".into(), custom.into());
            context(configuration)
        }

        /// When every module has rendered once, in milliseconds.
        fn complete(&self) -> u64 {
            let first = self.modules.iter().map(|module| module.renders[0].0);
            first.max().unwrap_or(0)
        }

        fn simulate(&self) -> Simulated {
            let names: Vec<String> = (0..self.modules.len()).map(Self::name).collect();
            let script: Vec<(&str, &[(u64, &str)])> = names
                .iter()
                .zip(&self.modules)
                .map(|(name, module)| (name.as_str(), module.renders.as_slice()))
                .collect();
            let settings = Settings {
                horizon: self.horizon,
                redraws: self.redraws,
            };
            simulate_in(settings, &self.context(), &script)
        }

        /// The prompts the modules compose, given which output each shows.
        fn compose(&self, shown: &[&str]) -> Prompts {
            let side = |right: bool| -> String {
                (0..self.modules.len())
                    .filter(|&index| self.modules[index].right == right)
                    .map(|index| shown[index])
                    .collect()
            };
            [side(false), side(true)]
        }
    }

    /// A module showing one of `outputs`, whose render may take longer than a
    /// day.
    fn module(outputs: &'static [&'static str]) -> impl Strategy<Value = Module> {
        let took = prop_oneof![9 => 0_u64..400, 1 => Just(DAY_AND_A_MILLISECOND)];
        (any::<bool>(), took, prop::sample::select(outputs)).prop_map(|(right, took, output)| {
            Module {
                right,
                renders: vec![(took, output)],
            }
        })
    }

    /// A prompt, some of whose modules show only nothing or `a`, so that two
    /// of them swapping what they show compose the same prompt.
    fn scenario() -> impl Strategy<Value = Scenario> {
        prop_oneof![Just(&OUTPUTS[..]), Just(&OUTPUTS[..2])].prop_flat_map(|outputs| {
            (
                prop::collection::vec(module(outputs), 1..=DISTINCT.len()),
                10_u64..100,
                any::<bool>(),
                prop::option::of(0_usize..3),
                prop::bool::weighted(0.1),
            )
                .prop_map(|(modules, fallback, asynchronous, redraws, short)| {
                    let mut scenario = Scenario {
                        modules,
                        fallback,
                        asynchronous,
                        redraws,
                        horizon: 0,
                    };
                    let complete = scenario.complete();
                    scenario.horizon = if short && complete > 0 {
                        complete - 1
                    } else {
                        complete + fallback + 1_000
                    };
                    scenario
                })
        })
    }

    /// What a stream must do, whatever its timetable: draw the prompts just
    /// as its modules show them, never the same twice running, at most a
    /// fallback late; and end once every module has rendered.
    fn check(scenario: &Scenario, simulated: &Simulated) -> Result<(), TestCaseError> {
        let index = |position: usize| -> usize {
            simulated.modules[position]
                .strip_prefix("custom.")
                .and_then(|index| index.parse().ok())
                .expect("a generated module")
        };
        let count = scenario.modules.len();
        let fallback = milliseconds(scenario.fallback);
        let complete = milliseconds(scenario.complete());
        let horizon = milliseconds(scenario.horizon);
        let finished = complete <= horizon;

        let mut shown = vec![""; count];
        // What the modules composed, from when.
        let mut composed = vec![(Duration::ZERO, scenario.compose(&shown))];
        let mut drawn: Vec<(Duration, &Prompts)> = Vec::new();
        for event in &simulated.events {
            match event {
                Event::Started(at, _) => {
                    prop_assert_eq!(Duration::ZERO, *at, "every module starts at once");
                }
                Event::Landed(at, position, text) => {
                    let module = index(*position);
                    shown[module] = text;
                    composed.push((*at, scenario.compose(&shown)));
                }
                Event::Drawn(at, prompts) => {
                    prop_assert_eq!(
                        &scenario.compose(&shown),
                        prompts,
                        "drawn as shown at {:?}",
                        at
                    );
                    if let Some(&(_, previous)) = drawn.last() {
                        prop_assert_ne!(previous, prompts, "drawn twice running");
                    }
                    drawn.push((*at, prompts));
                }
            }
        }
        let last = scenario.compose(&shown);

        let ends_by_horizon = complete + fallback <= horizon;
        match scenario.redraws {
            Some(redraws) => {
                prop_assert!(drawn.len() <= redraws + 1, "drawn {} times", drawn.len());
                if finished {
                    prop_assert!(simulated.ended || !ends_by_horizon, "ends once complete");
                } else {
                    prop_assert!(
                        drawn.len() <= redraws,
                        "the last draw waits for every module"
                    );
                    prop_assert!(!simulated.ended);
                }
            }
            None => {
                prop_assert!(simulated.ended || !ends_by_horizon, "nothing renders again");
                prop_assert!(finished || !simulated.ended);
            }
        }
        if simulated.ended {
            prop_assert_eq!(
                drawn.last().map(|&(_, prompts)| prompts),
                Some(&last),
                "ends as shown"
            );
        }

        if scenario.asynchronous {
            if scenario.redraws.is_none() {
                // Whenever the modules last showed something a fallback ago,
                // the shell shows that or something newer.
                let then =
                    std::iter::once(Duration::ZERO).chain(composed.iter().map(|&(at, _)| at));
                for at in then.map(|at| at + fallback).filter(|&at| at <= horizon) {
                    let shows = drawn.iter().rev().find(|&&(drawn, _)| drawn <= at);
                    let current = composed
                        .iter()
                        .enumerate()
                        .filter(|&(position, &(from, _))| {
                            let until = composed
                                .get(position + 1)
                                .map_or(Duration::MAX, |&(until, _)| until);
                            from <= at && until.saturating_add(fallback) >= at
                        });
                    let mut current = current.map(|(_, (_, prompts))| prompts);
                    prop_assert!(
                        shows.is_some_and(|&(_, shows)| current.any(|prompts| prompts == shows)),
                        "at {:?} the shell shows {:?}, over a fallback late",
                        at,
                        shows
                    );
                }
            }
        } else {
            prop_assert!(
                drawn.iter().all(|&(at, _)| at >= complete),
                "drawn before every module rendered"
            );
            if complete.max(fallback) <= horizon && finished {
                prop_assert!(
                    drawn
                        .first()
                        .is_some_and(|&(at, _)| at <= complete.max(fallback))
                );
            }
        }

        Ok(())
    }

    /// What `modules` show and how long each took to: those that show
    /// something, rendering once.
    fn visible(modules: &[Module]) -> Vec<(Duration, &'static str)> {
        modules
            .iter()
            .map(|module| (milliseconds(module.renders[0].0), module.renders[0].1))
            .filter(|(_, output)| !output.is_empty())
            .collect()
    }

    /// Modules that each render once, telling themselves apart.
    fn distinct(renders: impl IntoIterator<Item = (u64, bool)>) -> Vec<Module> {
        renders
            .into_iter()
            .zip(DISTINCT)
            .map(|((took, shows), output)| Module {
                right: false,
                renders: vec![(took, if shows { output } else { "" })],
            })
            .collect()
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(512))]

        #[test]
        fn a_stream_shows_its_modules_faithfully_and_promptly(scenario in scenario()) {
            check(&scenario, &scenario.simulate())?;
        }

        /// Modules never measured are waited for until the fallback, and the
        /// first paint shows all of them that have rendered by then.
        #[test]
        fn modules_never_measured_are_waited_for_until_the_fallback(
            took in prop::collection::vec(0_u64..120, 1..=DISTINCT.len()),
            fallback in 10_u64..100,
        ) {
            let modules = distinct(took.iter().map(|&took| (took, true)));
            let simulated = Scenario::plain(modules.clone(), fallback).simulate();
            let (first_paint, [prompt, _]) = simulated.drawn().next().unwrap();
            let rendered: String = visible(&modules)
                .into_iter()
                .filter(|&(took, _)| took <= first_paint)
                .map(|(_, output)| output)
                .collect();

            prop_assert_eq!(milliseconds(*took.iter().max().unwrap()).min(milliseconds(fallback)), first_paint);
            prop_assert_eq!(&rendered, prompt);
        }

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

    /// The main prompts drawn, and when, for modules that each take so long to
    /// show that.
    fn mains(renders: &[(u64, &'static str)]) -> Vec<(u128, String)> {
        let modules = renders.iter().map(|&render| Module {
            right: false,
            renders: vec![render],
        });
        Scenario::plain(modules.collect(), 50)
            .simulate()
            .drawn()
            .map(|(at, [main, _])| (at.as_millis(), main.clone()))
            .collect()
    }

    #[test]
    fn a_module_that_shows_nothing_holds_up_no_redraw() {
        // Were the one landing at 60 a change, `a` would be drawn at 110.
        assert_eq!(
            vec![(50, "".into()), (150, "a".into()), (500, "ab".into())],
            mains(&[(60, ""), (100, "a"), (500, "b")])
        );
    }

    #[test]
    fn a_change_that_composes_the_same_prompts_is_not_drawn() {
        // The right prompt leaves out line breaks.
        let module = |right, render| Module {
            right,
            renders: vec![render],
        };
        let modules = vec![module(false, (0, "a")), module(true, (100, "\n"))];
        let simulated = Scenario::plain(modules, 50).simulate();
        assert_eq!(1, simulated.drawn().count());
        assert!(simulated.ended);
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
        run(&context, None, &mut output, identity).unwrap();

        assert_eq!(DUMB_TERMINAL_PROMPT, print::get_prompt(&context));
        assert_eq!(
            vec![[DUMB_TERMINAL_PROMPT, DUMB_TERMINAL_PROMPT].map(str::to_owned)],
            read_prompts(&output)
        );
    }

    #[test]
    fn a_stream_ends_on_the_prompts_starship_prints() {
        let directory = tempfile::tempdir().unwrap();
        for asynchronous in [true, false] {
            let mut configuration = toml::toml! {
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
            configuration.insert(
                "async".to_owned(),
                toml::toml! { enabled = asynchronous }.into(),
            );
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
                run(&context_for(Target::Main), None, &mut output, identity).unwrap();

                let mut drawn = read_prompts(&output);
                assert_eq!(
                    Some([
                        print::get_prompt(&context_for(Target::Main)),
                        print::get_prompt(&context_for(Target::Right))
                    ]),
                    drawn.pop(),
                    "under {shell:?}"
                );
                assert!(
                    asynchronous || drawn.is_empty(),
                    "without async, drawn once complete"
                );
            }
        }
    }
}
