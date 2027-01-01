//! Stream the main and right prompts as their modules render, and keep them
//! current while the shell waits for input.
//!
//! A shell reads `main\0right\0` each time the prompts change, until the
//! stream ends: once nothing will change them again, or the moment the shell
//! stops reading. Modules render on the shared workers, from a thread the
//! stream never waits for: it ends the process instead.

mod bus;
mod process;
mod timings;

use std::collections::BTreeSet;
use std::io::{self, Write};
use std::sync::mpsc::{self, Receiver};
use std::thread::{self, Scope};
use std::time::{Duration, Instant, SystemTime};

use crate::context::{Context, Properties, Target};
use crate::formatter::StringFormatter;
use crate::modules;
use crate::parallel::WORKERS;
use crate::print::{self, DUMB_TERMINAL_PROMPT, Plan};
use crate::segment::Segment;

use bus::{Bus, Estimate, Rendering, Span};
use timings::Timings;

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
    let render = |position: usize, context: &Context| {
        let name = &*layout.plan.names[position];
        // Timed from when a worker starts it, not from when it was due.
        let start = Instant::now();
        let segments = print::isolated(name, || modules::handle(name, context))
            .map_or_else(Vec::new, |module| module.segments);
        let took = start.elapsed();
        // Asked only now, with what rendering found, such as a repository.
        let period = modules::period(name, context);
        // The stream may have ended without it.
        let _ = sender.send(Rendered {
            position,
            segments,
            took,
            period,
        });
    };
    let first = |position| render(position, context);
    let again = |position: usize| {
        // Only a custom module observes what a context keeps.
        if layout.plan.names[position].starts_with("custom.") {
            render(position, &context.renewed());
        } else {
            render(position, context);
        }
    };
    let timings = Timings::open(context);
    let mut session = Session::new(&layout, timings, redraws, Clock::now());
    thread::scope(|scope| {
        let mut workers = Workers {
            scope,
            first: &first,
            again: &again,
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

/// What a module shows, now that it has rendered, how long that took, and how
/// often it goes stale, if it does.
struct Rendered {
    position: usize,
    segments: Vec<Segment>,
    took: Duration,
    period: Option<Duration>,
}

/// How long a module takes for a thread of its own to be worth starting.
const SLOW: Duration = Duration::from_millis(50);

/// How the modules of a plan, by position, first render.
#[derive(Debug, Default, PartialEq, Eq)]
struct Schedule {
    /// Shared among the workers, each batch in turn on whichever takes it.
    batches: Vec<Vec<usize>>,
    /// Each on a thread of its own, for as long as it takes.
    alone: Vec<usize>,
}

impl Schedule {
    /// Modules known to take no time go in one batch, as handing each to a
    /// worker would take longer than rendering it. Slow ones render alone: they
    /// mostly wait, and as many as there are workers would hold up the rest.
    fn new(estimates: impl Iterator<Item = Option<Estimate>>) -> Self {
        let mut schedule = Self::default();
        let mut instant = Vec::new();
        for (position, estimate) in estimates.enumerate() {
            match estimate.map(Estimate::took) {
                Some(took) if took == Span::default() => instant.push(position),
                Some(took) if took.get() >= SLOW => schedule.alone.push(position),
                _ => schedule.batches.push(vec![position]),
            }
        }
        if !instant.is_empty() {
            schedule.batches.insert(0, instant);
        }
        schedule
    }
}

/// What renders modules for a stream: the workers, or a simulation of them.
trait Renderer {
    /// Starts rendering every module.
    fn start(&mut self, schedule: Schedule);

    /// Starts rendering the module at `position` again.
    fn render(&mut self, position: usize);

    /// Waits until a module renders or `deadline`, returning when it stopped
    /// and what rendered by then, or nothing once the stream is to end.
    fn wait(
        &mut self,
        deadline: Option<Instant>,
    ) -> Option<(Instant, impl Iterator<Item = Rendered> + '_)>;
}

/// Renders modules on the workers every render shares, and on threads of
/// their own.
struct Workers<'scope, 'environment, F, A> {
    scope: &'scope Scope<'scope, 'environment>,
    /// Renders a module for the first time.
    first: &'environment F,
    /// Renders a module that may observe something new.
    again: &'environment A,
    receiver: Receiver<Rendered>,
}

impl<'scope, F, A> Workers<'scope, '_, F, A> {
    /// Runs `job` on a thread of its own, or on this one if none starts.
    fn spawn(&self, job: impl FnOnce() + Clone + Send + 'scope) {
        if let Err(error) = thread::Builder::new().spawn_scoped(self.scope, job.clone()) {
            log::debug!("Rendering before drawing: {error}");
            job();
        }
    }
}

impl<F: Fn(usize) + Sync, A: Fn(usize) + Sync> Renderer for Workers<'_, '_, F, A> {
    fn start(&mut self, schedule: Schedule) {
        let first = self.first;
        let Schedule { mut batches, alone } = schedule;
        if crate::num_configured_starship_threads().is_some() {
            // Threads were limited on purpose: quick modules go first instead.
            batches.extend(alone.into_iter().map(|position| vec![position]));
        } else {
            for position in alone {
                self.spawn(move || first(position));
            }
        }
        // This thread only waits, so the one mapping counts as the caller.
        self.spawn(move || {
            let _caller = WORKERS.enter_render();
            WORKERS.map(&batches, |batch| batch.iter().copied().for_each(first));
        });
    }

    fn render(&mut self, position: usize) {
        let again = self.again;
        self.spawn(move || again(position));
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

/// The monotonic clock as of the start, and the wall clock refreshes follow.
struct Clock {
    start: Instant,
    wall: Wall,
}

enum Wall {
    /// The system's, read anew each time, however it has been set since.
    System,
    /// One that read this at the start, and ran with the monotonic clock.
    #[cfg(test)]
    Simulated(Duration),
}

impl Clock {
    fn now() -> Self {
        Self {
            start: Instant::now(),
            wall: Wall::System,
        }
    }

    /// What the wall clock read at `now`, since the Unix epoch.
    fn wall(&self, now: Instant) -> Duration {
        match self.wall {
            Wall::System => {
                let wall = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
                let since = Instant::now().saturating_duration_since(now);
                wall.unwrap_or_default().saturating_sub(since)
            }
            #[cfg(test)]
            Wall::Simulated(start) => start + (now - self.start),
        }
    }

    /// The next wall clock reading after `now` that is a multiple of `period`.
    fn next(&self, now: Instant, period: Duration) -> Option<Duration> {
        let wall = self.wall(now);
        let left = period.as_nanos() - wall.as_nanos().checked_rem(period.as_nanos())?;
        Some(wall + Duration::from_nanos(u64::try_from(left).ok()?))
    }
}

/// How long the time shown can stay wrong once the clock is set, or the machine
/// wakes, which a stream waiting for a monotonic deadline does not notice.
const LOOK_AT_THE_WALL: Duration = Duration::from_secs(1);

/// A module of the plan, as the stream shows it.
struct Slot {
    shown: Vec<Segment>,
    /// How often it renders again while the prompt is shown, if it does, as
    /// of its last render.
    period: Option<Duration>,
    /// How long it waits, at most, to read the wall clock again.
    patience: Duration,
    /// What it did for the previous prompt, until it renders for this one.
    estimate: Option<Estimate>,
    state: State,
}

#[derive(Clone, Copy)]
enum State {
    /// Rendering for this prompt, since then.
    Rendering(Instant),
    /// Rendering again, since then.
    Refreshing(Instant),
    /// Rendered, to render again once the wall clock reads this, if ever.
    Rendered(Option<Duration>),
}

impl Slot {
    fn new(module: &str, estimate: Option<Estimate>, start: Instant) -> Self {
        Self {
            shown: Vec::new(),
            period: None,
            patience: if module == "time" {
                LOOK_AT_THE_WALL
            } else {
                Duration::MAX
            },
            estimate,
            state: State::Rendering(start),
        }
    }

    /// Since when it has been rendering, if it is.
    const fn since(&self) -> Option<Instant> {
        match self.state {
            State::Rendering(since) | State::Refreshing(since) => Some(since),
            State::Rendered(_) => None,
        }
    }

    /// When it renders again by the wall clock, if it has rendered and does.
    const fn due(&self) -> Option<Duration> {
        match self.state {
            State::Rendered(due) => due,
            State::Rendering(_) | State::Refreshing(_) => None,
        }
    }

    /// Starts rendering again if the wall clock has reached its time, or has
    /// been set back more than a period before it.
    fn refresh(&mut self, now: Instant, wall: Duration) -> bool {
        let due = self
            .due()
            .zip(self.period)
            .is_some_and(|(due, period)| due <= wall || due > wall.saturating_add(period));
        if due {
            self.state = State::Refreshing(now);
        }
        due
    }

    /// When to look at the wall clock again for it.
    fn look(&self, now: Instant, wall: Duration) -> Option<Instant> {
        let wait = self.due()?.saturating_sub(wall).min(self.patience);
        Some(now + Span::from(wait))
    }

    /// Shows `segments`, which took `took` to render and go stale every
    /// `period` if ever, and returns whether that changes what it shows. Only
    /// its first render says what to expect of the next prompt.
    fn land(
        &mut self,
        segments: Vec<Segment>,
        took: Span,
        period: Option<Duration>,
        now: Instant,
        clock: &Clock,
    ) -> bool {
        let changed = self.shown != segments;
        self.shown = segments;
        self.period = period;
        if let State::Rendering(_) = self.state {
            let measured = if changed {
                Estimate::Changed(took)
            } else {
                Estimate::Unchanged(took)
            };
            self.estimate = Some(Estimate::after(self.estimate, measured));
        }
        self.state = State::Rendered(self.period.and_then(|period| clock.next(now, period)));
        changed
    }
}

struct Session<'a> {
    layout: &'a Layout<'a>,
    clock: Clock,
    slots: Vec<Slot>,
    bus: Bus,
    /// The prompts last drawn, once any have been.
    drawn: Option<Prompts>,
    /// How many more times the shell can draw, if that is limited.
    draws: Option<usize>,
    /// Whether modules that go stale render again.
    refreshes: bool,
    /// Where to keep what the modules did for the next prompt, until kept.
    timings: Option<Timings>,
}

impl<'a> Session<'a> {
    fn new(
        layout: &'a Layout<'a>,
        timings: Option<Timings>,
        redraws: Option<usize>,
        clock: Clock,
    ) -> Self {
        let configuration = &layout.context.root_config.asynchronous;
        // A shell that can draw only so often is done once it draws the whole
        // prompt, and leaves nothing to refresh.
        let refreshes = configuration.refresh && redraws.is_none();
        let names = &layout.plan.names;
        let estimates = timings
            .as_ref()
            .map_or_else(|| vec![None; names.len()], |it| it.estimates(names));
        let slots = names
            .iter()
            .zip(estimates)
            .map(|(name, estimate)| Slot::new(name, estimate, clock.start))
            .collect();
        let fallback = Duration::from_millis(configuration.bus.fallback);
        Self {
            layout,
            bus: Bus::new(clock.start, fallback.into()),
            clock,
            slots,
            drawn: None,
            // The first paint, and each redraw.
            draws: redraws.map(|redraws| redraws.saturating_add(1)),
            refreshes,
            timings,
        }
    }

    fn run(&mut self, renderer: &mut impl Renderer, output: &mut impl Sink) -> io::Result<()> {
        renderer.start(Schedule::new(self.slots.iter().map(|slot| slot.estimate)));
        let mut now = self.clock.start;
        loop {
            let departure = self.departure(now);
            let drawn = if departure.is_some_and(|departure| departure <= now) {
                self.draw(now, output)
            } else {
                Ok(())
            };
            // Once the prompt is whole and drawn, or the shell stopped reading.
            if self.rendered()
                && let Some(timings) = self.timings.take()
            {
                timings.keep(&self.report());
            }
            drawn?;
            if self.finished() {
                return Ok(());
            }

            let wall = self.clock.wall(now);
            for (position, slot) in self.slots.iter_mut().enumerate() {
                if slot.refresh(now, wall) {
                    renderer.render(position);
                }
            }
            let departure = self.departure(now);
            let looks = self.slots.iter().filter_map(|slot| slot.look(now, wall));
            let Some((then, rendered)) = renderer.wait(looks.chain(departure).min()) else {
                return Ok(());
            };
            now = then;
            for Rendered {
                position,
                segments,
                took,
                period,
            } in rendered
            {
                let took = Span::from(took);
                let period = period.filter(|_| self.refreshes);
                if self.slots[position].land(segments, took, period, now, &self.clock) {
                    self.bus.board(now);
                }
            }
        }
    }

    /// When to draw, if there is anything to.
    fn departure(&self, now: Instant) -> Option<Instant> {
        let configuration = &self.layout.context.root_config.asynchronous;
        // A shell that waits for every module does so however long it takes,
        // and the last draw of one that can draw only so often is complete.
        let whole = !configuration.enabled || self.draws == Some(1);
        if whole && !self.rendered() {
            return None;
        }
        // Without async, whatever refreshes is waited for like the first time.
        let adaptive = configuration.enabled && configuration.bus.adaptive;
        let rendering = self.slots.iter().filter_map(|slot| {
            Some(Rendering {
                since: slot.since()?,
                estimate: slot.estimate.filter(|_| adaptive),
            })
        });
        self.bus.departure(now, rendering)
    }

    fn draw(&mut self, now: Instant, output: &mut impl Sink) -> io::Result<()> {
        self.bus.leave();
        let prompts = self.layout.compose(&self.slots);
        // Modules can change without changing what they compose.
        if self.drawn.as_ref() != Some(&prompts) {
            output.draw(&prompts)?;
            self.bus.drew(now);
            self.drawn = Some(prompts);
            self.draws = self.draws.map(|draws| draws.saturating_sub(1));
        }
        Ok(())
    }

    /// Whether every module has rendered for this prompt.
    fn rendered(&self) -> bool {
        self.slots
            .iter()
            .all(|slot| !matches!(slot.state, State::Rendering(_)))
    }

    /// Whether nothing is left to render, or to draw.
    fn finished(&self) -> bool {
        self.bus.is_empty()
            && self
                .slots
                .iter()
                .all(|slot| matches!(slot.state, State::Rendered(None)))
    }

    /// What each module did for this prompt, for the next.
    fn report(&self) -> String {
        let names = self.layout.plan.names.iter().map(AsRef::as_ref);
        timings::report(
            names
                .zip(&self.slots)
                .filter_map(|(name, slot)| Some((name, slot.estimate?))),
        )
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
    #[cfg(unix)]
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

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
        /// How often each module goes stale, as its renders report.
        periods: Vec<Option<Duration>>,
        horizon: Instant,
        /// When each render lands, and what it shows after how long.
        rendering: Vec<(Instant, usize, &'a str, Duration)>,
        /// How many times running the stream has waited for nothing.
        idle: usize,
        reached_horizon: bool,
    }

    impl Renderer for Simulation<'_> {
        fn start(&mut self, schedule: Schedule) {
            let mut modules = [schedule.batches.concat(), schedule.alone].concat();
            modules.sort_unstable();
            assert!(modules.iter().copied().eq(0..self.renders.len()));
            for position in modules {
                self.render(position);
            }
        }

        fn render(&mut self, position: usize) {
            let &(took, text) = self.renders[position].next().expect("a render");
            self.world.log(Event::Started(self.world.since(), position));
            let took = milliseconds(took);
            self.rendering
                .push((self.world.now.get() + took, position, text, took));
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
                .map(|(_, position, text, took)| {
                    self.world
                        .log(Event::Landed(self.world.since(), position, text.to_owned()));
                    let segments = if text.is_empty() {
                        Vec::new()
                    } else {
                        Segment::from_text(None, text)
                    };
                    Rendered {
                        position,
                        segments,
                        took,
                        period: self.periods[position],
                    }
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
        /// The wall clock at the start, in milliseconds since the Unix epoch.
        wall: u64,
        horizon: u64,
        redraws: Option<usize>,
    }

    impl Default for Settings {
        fn default() -> Self {
            Self {
                wall: 0,
                horizon: 60_000,
                redraws: None,
            }
        }
    }

    struct Simulated {
        events: Vec<Event>,
        /// The modules of the plan, by position.
        modules: Vec<String>,
        /// The report the next stream of the session reads.
        kept: String,
        /// What the session would report by the end.
        report: String,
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

        /// When each main prompt was drawn, in milliseconds, and what it was.
        fn mains(&self) -> Vec<(u64, &str)> {
            self.drawn()
                .map(|(at, [main, _])| (at.as_millis().try_into().unwrap(), main.as_str()))
                .collect()
        }
    }

    /// Simulates a prompt whose modules did what `previous` reports for the
    /// one before.
    fn simulate_in(
        settings: Settings,
        context: &Context,
        previous: &str,
        script: Script,
    ) -> Simulated {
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
            periods: modules
                .iter()
                .map(|module| crate::modules::period(module, context))
                .collect(),
            horizon: start + milliseconds(settings.horizon),
            rendering: Vec::new(),
            idle: 0,
            reached_horizon: false,
        };
        let clock = Clock {
            start,
            wall: Wall::Simulated(milliseconds(settings.wall)),
        };
        let directory = tempfile::tempdir().unwrap();
        let timings = |second| {
            Timings::at(
                directory.path().to_path_buf(),
                "key",
                &context.current_dir,
                SystemTime::UNIX_EPOCH + Duration::from_secs(second),
            )
        };
        timings(1).keep(previous);
        let mut session = Session::new(&layout, Some(timings(2)), settings.redraws, clock);
        session.run(&mut simulation, &mut &world).unwrap();
        Simulated {
            events: world.events.take(),
            modules,
            kept: timings(3).reported().to_owned(),
            report: session.report(),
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
        previous: Option<Estimate>,
        /// How often it renders again, in milliseconds, if it does.
        period: Option<u64>,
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
        adaptive: bool,
        refresh: bool,
        redraws: Option<usize>,
        wall: u64,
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
                adaptive: true,
                refresh: true,
                redraws: None,
                wall: 0,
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
                .map(|(index, module)| {
                    let refresh = i64::try_from(module.period.unwrap_or(0)).unwrap();
                    let configuration = toml::toml! { command = "generated" refresh = refresh };
                    (index.to_string(), configuration.into())
                })
                .collect();
            let (enabled, refresh, adaptive) = (self.asynchronous, self.refresh, self.adaptive);
            let fallback = i64::try_from(self.fallback).unwrap();
            let mut configuration = toml::toml! {
                add_newline = false
                [async]
                enabled = enabled
                refresh = refresh
                [async.bus]
                adaptive = adaptive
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
                wall: self.wall,
                horizon: self.horizon,
                redraws: self.redraws,
            };
            simulate_in(settings, &self.context(), &self.previous(), &script)
        }

        /// What the previous prompt reported.
        fn previous(&self) -> String {
            let names: Vec<String> = (0..self.modules.len()).map(Self::name).collect();
            let modules = names.iter().zip(&self.modules);
            timings::report(
                modules.filter_map(|(name, module)| Some((name.as_str(), module.previous?))),
            )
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

    fn estimate() -> impl Strategy<Value = Option<Estimate>> {
        prop_oneof![
            Just(None),
            (0_u64..400).prop_map(|took| Some(Estimate::Unchanged(Span::from(milliseconds(took))))),
            (0_u64..400).prop_map(|took| Some(Estimate::Changed(Span::from(milliseconds(took))))),
        ]
    }

    /// A module showing one of `outputs`, which refreshes every `period`
    /// milliseconds if `live` would have it, or else whose first render may
    /// take longer than a day.
    fn module(
        live: bool,
        outputs: &'static [&'static str],
        period: u64,
    ) -> impl Strategy<Value = Module> {
        let first = if live {
            (0_u64..400).boxed()
        } else {
            prop_oneof![9 => 0_u64..400, 1 => Just(DAY_AND_A_MILLISECOND)].boxed()
        };
        // Refreshes that take one of a few durations land together, and some
        // take longer than the stream is watched.
        let again = prop_oneof![
            4 => prop::sample::select(&[0_u64, 5, 20][..]),
            4 => 0_u64..400,
            1 => Just(60_000_u64),
        ];
        let period = if live {
            prop::option::of(Just(period)).boxed()
        } else {
            Just(None).boxed()
        };
        let output = prop::sample::select(outputs);
        (
            estimate(),
            period,
            any::<bool>(),
            (first, output.clone()),
            prop::collection::vec((again, output), 0..3),
        )
            .prop_map(|(previous, period, right, first, again)| Module {
                previous,
                period,
                right,
                renders: std::iter::once(first).chain(again).collect(),
            })
    }

    /// A prompt that refreshes, or one that may take longer than a day, its
    /// modules refreshing together, if at all: every hundred milliseconds or
    /// more, or sooner than a bus leaves. Some show only nothing or `a`, so
    /// that two of them swapping what they show compose the same prompt.
    fn scenario() -> impl Strategy<Value = Scenario> {
        (
            any::<bool>(),
            prop_oneof![Just(&OUTPUTS[..]), Just(&OUTPUTS[..2])],
            prop_oneof![1_u64..40, 100_u64..1_500],
        )
            .prop_flat_map(|(live, outputs, period)| {
                (
                    prop::collection::vec(module(live, outputs, period), 1..=DISTINCT.len()),
                    10_u64..100,
                    any::<bool>(),
                    any::<bool>(),
                    any::<bool>(),
                    prop::option::of(0_usize..3),
                    0_u64..2_000,
                    prop::bool::weighted(0.1),
                )
                    .prop_map(
                        move |(
                            modules,
                            fallback,
                            asynchronous,
                            adaptive,
                            refresh,
                            redraws,
                            wall,
                            short,
                        )| {
                            let mut scenario = Scenario {
                                modules,
                                fallback,
                                asynchronous,
                                adaptive,
                                refresh: refresh && live,
                                redraws,
                                wall,
                                horizon: 0,
                            };
                            let complete = scenario.complete();
                            scenario.horizon = if short && complete > 0 {
                                complete - 1
                            } else if live {
                                1_500
                            } else {
                                complete + fallback + 1_000
                            };
                            scenario
                        },
                    )
            })
    }

    /// What a stream must do, whatever its timetable: draw the prompts just
    /// as its modules show them, never the same twice running, never within
    /// a pause of the last, and at most a fallback or a pause late; render again exactly as the wall clock turns over each
    /// period; end exactly when nothing will change the prompts again, or
    /// once complete for a shell that can draw only so often; and keep what
    /// each module did for this prompt as soon as each has rendered once.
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
        let period = |module: usize| {
            scenario.modules[module]
                .period
                .filter(|_| scenario.refresh && scenario.redraws.is_none())
                .map(milliseconds)
        };

        let mut shown = vec![""; count];
        // What the modules composed, from when.
        let mut composed = vec![(Duration::ZERO, scenario.compose(&shown))];
        let mut drawn: Vec<(Duration, &Prompts)> = Vec::new();
        let mut landed: Vec<Option<Duration>> = vec![None; count];
        let mut due: Vec<Option<Duration>> = vec![None; count];
        let mut first: Vec<Option<(Duration, &str)>> = vec![None; count];
        for event in &simulated.events {
            match event {
                Event::Started(at, position) => {
                    let module = index(*position);
                    match landed[module] {
                        None => prop_assert_eq!(Duration::ZERO, *at, "every module starts at once"),
                        Some(_) => {
                            prop_assert_eq!(due[module], Some(*at), "rendered again when due")
                        }
                    }
                    due[module] = None;
                }
                Event::Landed(at, position, text) => {
                    let module = index(*position);
                    shown[module] = text;
                    landed[module] = Some(*at);
                    first[module].get_or_insert((*at, text));
                    // The first instant after it at which the wall clock
                    // reads a whole number of periods.
                    due[module] = period(module).map(|period| {
                        let wall = (milliseconds(scenario.wall) + *at).as_nanos();
                        let left = period.as_nanos() - wall % period.as_nanos();
                        *at + Duration::from_nanos(left.try_into().unwrap())
                    });
                    composed.push((*at, scenario.compose(&shown)));
                }
                Event::Drawn(at, prompts) => {
                    prop_assert_eq!(
                        &scenario.compose(&shown),
                        prompts,
                        "drawn as shown at {:?}",
                        at
                    );
                    if let Some(&(last, previous)) = drawn.last() {
                        prop_assert!(*at - last >= bus::PAUSE, "a flash at {:?}", at);
                        prop_assert_ne!(previous, prompts, "drawn twice running");
                    }
                    drawn.push((*at, prompts));
                }
            }
        }
        let last = scenario.compose(&shown);

        // Every refresh that fell due while the stream went on started.
        if !simulated.ended {
            for (module, due) in due.iter().enumerate() {
                prop_assert!(
                    due.is_none_or(|due| due >= horizon),
                    "custom.{} never refreshed",
                    module
                );
            }
        }

        // A change can land just after a draw.
        let late = fallback.max(bus::PAUSE);
        let ends_by_horizon = complete + late <= horizon;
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
            None if scenario.refresh
                && scenario
                    .modules
                    .iter()
                    .any(|module| module.period.is_some()) =>
            {
                prop_assert!(!simulated.ended, "a refreshing prompt never settles");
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
                let first = drawn.first().map(|&(at, _)| at);
                prop_assert!(fallback > horizon || first.is_some_and(|at| at <= fallback));
                // Whenever the modules last showed something that long ago,
                // the shell shows that or something newer.
                let then =
                    std::iter::once(Duration::ZERO).chain(composed.iter().map(|&(at, _)| at));
                for at in then.map(|at| at + late).filter(|&at| at <= horizon) {
                    let shows = drawn.iter().rev().find(|&&(drawn, _)| drawn <= at);
                    let current = composed
                        .iter()
                        .enumerate()
                        .filter(|&(position, &(from, _))| {
                            let until = composed
                                .get(position + 1)
                                .map_or(Duration::MAX, |&(until, _)| until);
                            from <= at && until.saturating_add(late) >= at
                        });
                    let mut current = current.map(|(_, (_, prompts))| prompts);
                    prop_assert!(
                        shows.is_some_and(|&(_, shows)| current.any(|prompts| prompts == shows)),
                        "at {:?} the shell shows {:?}, which is too old",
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

        let report = timings::report(simulated.modules.iter().enumerate().map(
            |(position, name)| {
                let module = index(position);
                let (took, text) = first[module].unwrap_or_default();
                let measured = if text.is_empty() {
                    Estimate::Unchanged(Span::from(took))
                } else {
                    Estimate::Changed(Span::from(took))
                };
                (
                    name.as_str(),
                    Estimate::after(scenario.modules[module].previous, measured),
                )
            },
        ));
        if finished {
            prop_assert_eq!(&report, &simulated.kept, "kept once every module rendered");
            prop_assert_eq!(&report, &simulated.report, "refreshes measure nothing");
        } else {
            prop_assert_eq!(
                &scenario.previous(),
                &simulated.kept,
                "kept before every module rendered"
            );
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
    fn distinct(renders: impl IntoIterator<Item = (Option<Estimate>, u64, bool)>) -> Vec<Module> {
        renders
            .into_iter()
            .zip(DISTINCT)
            .map(|((previous, took, shows), output)| Module {
                previous,
                period: None,
                right: false,
                renders: vec![(took, if shows { output } else { "" })],
            })
            .collect()
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(512))]

        #[test]
        fn a_stream_shows_its_modules_faithfully_and_promptly(scenario in scenario()) {
            let simulated = scenario.simulate();
            check(&scenario, &simulated)?;

            // Without adaptive planning, or without async, what any module
            // did for the previous prompt makes no difference.
            if !(scenario.asynchronous && scenario.adaptive) {
                let mut unmeasured = scenario.clone();
                for module in &mut unmeasured.modules {
                    module.previous = None;
                }
                prop_assert_eq!(&simulated.events, &unmeasured.simulate().events);
            }
        }

        /// When every module does what it did before, no other way
        /// to draw it has less waiting.
        #[test]
        fn true_estimates_make_for_the_least_waiting(
            modules in prop::collection::vec((0_u64..300, any::<bool>()), 1..=DISTINCT.len()),
            fallback in 10_u64..100,
        ) {
            let modules = distinct(modules.into_iter().map(|(took, shows)| {
                let span = Span::from(milliseconds(took));
                let previous = if shows {
                    Estimate::Changed(span)
                } else {
                    Estimate::Unchanged(span)
                };
                (Some(previous), took, shows)
            }));
            let simulated = Scenario::plain(modules.clone(), fallback).simulate();
            let drawn = simulated.mains();
            let mut landings: Vec<(u64, &str)> = visible(&modules)
                .into_iter()
                .map(|(took, output)| (took.as_millis().try_into().unwrap(), output))
                .collect();
            landings.sort_unstable();
            let waited: u64 = landings
                .iter()
                .map(|(took, output)| {
                    let (at, _) = drawn.iter().find(|(_, main)| main.contains(output)).unwrap();
                    at - took
                })
                .sum();
            let took: Vec<u64> = landings.iter().map(|&(took, _)| took).collect();

            prop_assert_eq!(bus::tests::least_waiting(fallback, &took), drawn[0].0 + waited, "{:?}", drawn);
        }

        /// Modules never measured are waited for until the fallback, and the
        /// first paint shows all of them that have rendered by then.
        #[test]
        fn modules_never_measured_are_waited_for_until_the_fallback(
            took in prop::collection::vec(0_u64..120, 1..=DISTINCT.len()),
            fallback in 10_u64..100,
        ) {
            let modules = distinct(took.iter().map(|&took| (None, took, true)));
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

    #[test]
    fn a_refresh_falls_due_by_the_wall_clock_however_it_is_set() {
        let now = Instant::now();
        let at = Duration::from_secs;
        let due_at_100 = || Slot {
            shown: Vec::new(),
            period: Some(at(60)),
            patience: LOOK_AT_THE_WALL,
            estimate: None,
            state: State::Rendered(Some(at(100))),
        };
        for (wall, due, why) in [
            (99, false, "before its time"),
            (100, true, "at its time"),
            (
                3_600,
                true,
                "the clock set forward, or the machine woken from sleep",
            ),
            (39, true, "the clock set back by more than a period"),
        ] {
            assert_eq!(due, due_at_100().refresh(now, at(wall)), "{why}");
        }
        // Looked for as its time comes, and meanwhile every second, in case
        // the clock is set before then.
        for (wall, look) in [
            (milliseconds(99_750), milliseconds(250)),
            (at(40), LOOK_AT_THE_WALL),
            (at(101), Duration::ZERO),
        ] {
            assert_eq!(Some(now + look), due_at_100().look(now, wall));
        }
        let mut patient = due_at_100();
        patient.patience = Duration::MAX;
        assert_eq!(
            Some(now + at(60)),
            patient.look(now, at(40)),
            "a module that shows no time wakes the stream only when due"
        );
    }

    #[test]
    fn the_wall_clock_reads_what_it_read_at_the_instant_asked_about() {
        let clock = Clock::now();
        let second_ago = Instant::now() - Duration::from_secs(1);
        let then = clock.wall(second_ago);
        let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
        let behind = now.unwrap() - then;
        assert!(
            (Duration::from_secs(1)..Duration::from_secs(2)).contains(&behind),
            "{behind:?} behind"
        );
    }

    /// Too rare to generate: modules that refresh together and swap what they
    /// show compose the same prompt again, which is not drawn again.
    #[test]
    fn modules_that_swap_what_they_show_draw_nothing_new() {
        let swapping = |shown: [&'static str; 2]| Module {
            previous: None,
            period: Some(1_000),
            right: false,
            renders: vec![(1, shown[0]), (1, shown[1])],
        };
        let mut scenario = Scenario::plain(vec![swapping(["a", ""]), swapping(["", "a"])], 50);
        scenario.horizon = 3_500;
        let simulated = scenario.simulate();

        assert_eq!(vec![(1, "a")], simulated.mains());
        assert!(!simulated.ended, "both run again each second");
    }

    #[test]
    fn modules_are_scheduled_by_what_they_took_before() {
        let took = |it| Some(Estimate::Changed(milliseconds(it).into()));
        let nothing = Some(Estimate::Unchanged(milliseconds(0).into()));
        let schedule = |estimates: &[Option<Estimate>]| {
            let Schedule { batches, alone } = Schedule::new(estimates.iter().copied());
            (batches, alone)
        };

        assert_eq!(
            (vec![vec![0, 5], vec![1], vec![2]], vec![3, 4]),
            schedule(&[took(0), None, took(49), took(50), took(5_000), nothing])
        );
        assert_eq!(
            (vec![vec![0, 1]], vec![]),
            schedule(&[took(0), nothing]),
            "a prompt that takes no time needs no helper"
        );
        assert_eq!((vec![], vec![]), schedule(&[]));
    }

    #[test]
    fn slow_modules_hold_up_neither_each_other_nor_the_rest() {
        // More than there are workers, and one shared among them.
        let alone = crate::num_threads() + 1;
        let barrier = AtomicUsize::new(0);
        let (sender, receiver) = mpsc::channel();
        let render = |position| {
            barrier.fetch_add(1, Ordering::SeqCst);
            let deadline = Instant::now() + Duration::from_secs(10);
            while barrier.load(Ordering::SeqCst) <= alone && Instant::now() < deadline {
                thread::yield_now();
            }
            let met = barrier.load(Ordering::SeqCst) > alone;
            sender.send((position, met)).unwrap();
        };
        thread::scope(|scope| {
            let mut workers = Workers {
                scope,
                first: &render,
                again: &|_| unreachable!("nothing refreshes"),
                receiver: mpsc::channel().1,
            };
            workers.start(Schedule {
                batches: vec![vec![alone]],
                alone: (0..alone).collect(),
            });
        });

        let mut met: Vec<_> = receiver.try_iter().collect();
        met.sort_unstable();
        assert!(met.into_iter().eq((0..=alone).map(|it| (it, true))));
    }

    #[test]
    fn time_refreshes_follow_configured_zone_boundaries_and_dst() {
        for (format, zone, wall, before, after) in [
            (
                "%F",
                "-4",
                "2026-10-16T03:59:59.750Z",
                "2026-10-15",
                "2026-10-16",
            ),
            ("%H", "+5.75", "2026-10-16T06:14:59.750Z", "11", "12"),
            (
                "%Z",
                "America/New_York",
                "2026-11-01T05:59:59.750Z",
                "EDT",
                "EST",
            ),
            (
                "%:z",
                "America/New_York",
                "2026-11-01T05:59:59.750Z",
                "-04:00",
                "-05:00",
            ),
        ] {
            let mut configuration = toml::toml! {
                add_newline = false
                format = "$time"
                time.disabled = false
            };
            let time = configuration["time"].as_table_mut().unwrap();
            time.insert("time_format".to_owned(), format.into());
            time.insert("utc_time_offset".to_owned(), zone.into());
            let wall: jiff::Timestamp = wall.parse().unwrap();
            let renders = [(1, before), (1, after)];
            let simulated = simulate_in(
                Settings {
                    wall: u64::try_from(wall.as_millisecond()).unwrap(),
                    horizon: 500,
                    ..Settings::default()
                },
                &context(configuration),
                "time=1",
                &[("time", &renders)],
            );
            assert_eq!(
                simulated.mains(),
                vec![(1, before), (251, after)],
                "{format} in {zone}"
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
        run(&context, None, &mut output, identity).unwrap();

        assert_eq!(DUMB_TERMINAL_PROMPT, print::get_prompt(&context));
        assert_eq!(
            vec![[DUMB_TERMINAL_PROMPT, DUMB_TERMINAL_PROMPT].map(str::to_owned)],
            read_prompts(&output)
        );
    }

    /// A shell that stops reading once it has been drawn so many prompts.
    struct ClosesAfter {
        draws: usize,
        drawn: Vec<Prompts>,
    }

    impl Sink for ClosesAfter {
        fn draw(&mut self, prompts: &Prompts) -> io::Result<()> {
            if self.drawn.len() == self.draws {
                return Err(io::ErrorKind::BrokenPipe.into());
            }
            self.drawn.push(prompts.clone());
            Ok(())
        }
    }

    #[test]
    fn a_stream_keeps_its_prompt_current_until_the_shell_stops_reading() {
        let context = context(toml::toml! {
            add_newline = false
            format = "$time"
            time.disabled = false
            time.time_format = "%T%.f"
        });
        let mut shell = ClosesAfter {
            draws: 4,
            drawn: Vec::new(),
        };

        let error = run(&context, None, &mut shell, identity).unwrap_err();
        assert_eq!(io::ErrorKind::BrokenPipe, error.kind());
        assert_eq!(4, shell.drawn.len());
        assert!(shell.drawn.windows(2).all(|pair| pair[0] != pair[1]));
    }

    /// A shell that creates a marker once drawn the first prompts, and stops
    /// reading once drawn prompts showing `until`, or at a deadline.
    #[cfg(unix)]
    struct Watching {
        written: Vec<u8>,
        marker: PathBuf,
        until: &'static str,
        deadline: Instant,
    }

    #[cfg(unix)]
    impl Write for Watching {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            let shown = String::from_utf8_lossy(&self.written).contains(self.until);
            if shown || Instant::now() >= self.deadline {
                return Err(io::ErrorKind::BrokenPipe.into());
            }
            self.written.extend_from_slice(bytes);
            std::fs::write(&self.marker, "")?;
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_module_rendering_again_finds_what_appeared_since() {
        let directory = tempfile::tempdir().unwrap();
        let mut context = context(toml::toml! {
            add_newline = false
            format = "${custom.found}$time"
            time.disabled = false
            time.time_format = "%.3f"
            [custom.found]
            command = "printf found"
            detect_files = ["marker"]
            when = false
            format = "$output"
            refresh = 50
        });
        context.current_dir = directory.path().to_path_buf();
        let mut shell = Watching {
            written: Vec::new(),
            marker: directory.path().join("marker"),
            until: "found",
            deadline: Instant::now() + Duration::from_secs(20),
        };

        let error = run(&context, None, &mut shell, identity).unwrap_err();
        assert_eq!(io::ErrorKind::BrokenPipe, error.kind());
        let prompts = read_prompts(&shell.written);
        assert!(!prompts[0][0].contains("found"), "{:?}", prompts[0]);
        assert!(
            prompts.iter().any(|[main, _]| main.contains("found")),
            "a refresh kept what the first render observed, to {:?}",
            prompts.last()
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
