//! When a streamed prompt is drawn.
//!
//! Each change a module makes to the prompt boards a bus, which draws
//! everything aboard when it leaves; the prompt itself boards at the start.
//! Draws in quick succession flash, so a bus never leaves within a pause of
//! the last draw. Within that it leaves when everything still to be drawn, by
//! it and by those after it, waits the least in all, going by how long each
//! module took for the previous prompt.
//!
//! A bus waits at most a fallback after its first change boarded, or for the
//! pause to pass. It waits that long for a module that is later than
//! expected, or was never measured.

use std::collections::HashMap;
use std::num::NonZeroU32;
use std::ops::Add;
use std::time::{Duration, Instant};

/// How long a draw stays up, at least. Any sooner, and replacing it looks like
/// a flash instead of a change.
pub const PAUSE: Duration = Duration::from_millis(100);

/// A span of time a stream plans with: at most a day, longer than anything a
/// prompt waits for, and short enough that adding up as many as a stream ever
/// holds cannot overflow. Longer ones are taken as a day.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Span(Duration);

impl Span {
    pub const MAX: Self = Self(Duration::from_secs(24 * 60 * 60));

    pub const fn get(self) -> Duration {
        self.0
    }
}

impl From<Duration> for Span {
    fn from(duration: Duration) -> Self {
        Self(duration.min(Self::MAX.0))
    }
}

impl Add<Span> for Instant {
    type Output = Self;

    fn add(self, span: Span) -> Self {
        self + span.0
    }
}

/// What a module did for the previous prompt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Estimate {
    /// Changed the prompt, after rendering for this long.
    Changed(Span),
    /// Left the prompt as it was, after rendering for this long: showed
    /// nothing, or what it already showed.
    Unchanged(Span),
}

impl Estimate {
    /// How long it rendered.
    pub const fn took(self) -> Span {
        match self {
            Self::Changed(took) | Self::Unchanged(took) => took,
        }
    }

    /// What a module is expected to do, having done `measured` when it was
    /// expected to do `previous`. A quarter of the weight goes to a new
    /// measurement of how long it takes, so that one slow prompt moves the
    /// estimate without replacing it.
    pub fn after(previous: Option<Self>, measured: Self) -> Self {
        match (previous, measured) {
            (Some(Self::Changed(estimate)), Self::Changed(took)) => {
                Self::Changed(Span((estimate.0 * 3 + took.0) / 4))
            }
            _ => measured,
        }
    }
}

/// A module still rendering, as the bus sees it.
#[derive(Clone, Copy, Debug)]
pub struct Rendering {
    pub since: Instant,
    /// What it did for the previous prompt, if that is known.
    pub estimate: Option<Estimate>,
}

/// What a module still rendering is expected to do.
enum Forecast {
    /// Change the prompt then.
    Lands(Instant),
    /// Change it at any moment: it is late, or was never measured.
    Unknown,
    /// Leave it as it is.
    Nothing,
}

impl Rendering {
    fn forecast(self, now: Instant) -> Forecast {
        match self.estimate {
            Some(Estimate::Unchanged(_)) => Forecast::Nothing,
            Some(Estimate::Changed(took)) if self.since + took > now => {
                Forecast::Lands(self.since + took)
            }
            Some(Estimate::Changed(_)) | None => Forecast::Unknown,
        }
    }
}

/// When a bus can leave: at any time from `opens` to `closes`.
#[derive(Clone, Copy)]
struct Window {
    opens: Instant,
    closes: Instant,
}

impl Window {
    /// The window, from `now` on, of a bus that waits `fallback` from `since`,
    /// after a draw at `drawn`.
    fn new(now: Instant, since: Instant, fallback: Span, drawn: Option<Instant>) -> Self {
        let opens = drawn.map_or(now, |drawn| now.max(drawn + PAUSE));
        Self {
            opens,
            closes: opens.max(since + fallback),
        }
    }
}

/// The changes waiting to be drawn.
pub struct Bus {
    fallback: Span,
    aboard: Option<Aboard>,
    /// When the prompt was last drawn, if it has been.
    drawn: Option<Instant>,
}

/// A bus with something aboard.
#[derive(Clone, Copy)]
struct Aboard {
    /// When what is aboard longest boarded.
    since: Instant,
    /// How many changes are aboard, the prompt itself counting as one.
    count: NonZeroU32,
}

impl Bus {
    /// The bus of a stream started at `start`, with the prompt itself aboard.
    pub const fn new(start: Instant, fallback: Span) -> Self {
        Self {
            fallback,
            aboard: Some(Aboard {
                since: start,
                count: NonZeroU32::MIN,
            }),
            drawn: None,
        }
    }

    /// A change boards at `now`.
    pub fn board(&mut self, now: Instant) {
        self.aboard = Some(self.aboard.map_or(
            Aboard {
                since: now,
                count: NonZeroU32::MIN,
            },
            |aboard| Aboard {
                count: aboard.count.saturating_add(1),
                ..aboard
            },
        ));
    }

    pub const fn is_empty(&self) -> bool {
        self.aboard.is_none()
    }

    /// The bus leaves.
    pub const fn leave(&mut self) {
        self.aboard = None;
    }

    /// The prompt was drawn at `now`.
    pub const fn drew(&mut self, now: Instant) {
        self.drawn = Some(now);
    }

    /// When the bus leaves, if anything is aboard, given the modules still
    /// rendering.
    pub fn departure(
        &self,
        now: Instant,
        rendering: impl IntoIterator<Item = Rendering>,
    ) -> Option<Instant> {
        let aboard = self.aboard?;
        let window = Window::new(now, aboard.since, self.fallback, self.drawn);
        let mut landings = Vec::new();
        for module in rendering {
            match module.forecast(now) {
                Forecast::Lands(at) => landings.push(at),
                Forecast::Unknown => return Some(window.closes),
                Forecast::Nothing => {}
            }
        }
        // How long it has waited already no draw can change.
        let aboard = Aboard {
            since: now,
            ..aboard
        };
        let draw = Planner::new(self.fallback, landings).best(aboard, 0, window);
        Some(draw.at)
    }
}

/// A draw, and how long every change waits in all, with the best draws after
/// it.
#[derive(Clone, Copy)]
struct Draw {
    at: Instant,
    waiting: Duration,
}

/// Finds the draws that keep changes waiting the least.
struct Planner {
    fallback: Span,
    /// When each change is expected, in order.
    landings: Vec<Instant>,
    /// How long everything from a landing on waits, after a draw at some time.
    known: HashMap<(usize, Instant), Duration>,
}

impl Planner {
    fn new(fallback: Span, mut landings: Vec<Instant>) -> Self {
        landings.sort_unstable();
        Self {
            fallback,
            landings,
            known: HashMap::new(),
        }
    }

    /// The best draw in `window` of what is `aboard` and lands by then, out of
    /// the landings from `next` on. Of equals, the soonest.
    fn best(&mut self, aboard: Aboard, next: usize, window: Window) -> Draw {
        let mut best: Option<Draw> = None;
        for at in self.draws(next, window) {
            let later = next + self.landings[next..].partition_point(|&landing| landing <= at);
            let landed = self.landings[next..later].iter();
            let waiting = (at - aboard.since) * aboard.count.get()
                + landed.map(|&landing| at - landing).sum::<Duration>();
            // What this draws waits only longer for any after it.
            if best.is_some_and(|best| waiting >= best.waiting) {
                break;
            }
            let waiting = waiting + self.rest(later, at);
            if best.is_none_or(|best| waiting < best.waiting) {
                best = Some(Draw { at, waiting });
            }
        }
        best.expect("a window holds a draw")
    }

    /// Every draw in `window` worth a try, in order.
    ///
    /// Any draw could be earlier, and keep less waiting, until the window
    /// opens, or until it or one a few pauses after it would miss a landing it
    /// is just in time for. Each of those draws something, so there are no
    /// more of them than landings up to that one.
    fn draws(&self, next: usize, window: Window) -> Vec<Instant> {
        let mut draws = vec![window.opens];
        for (pauses, &landing) in (0..).zip(&self.landings[next..]) {
            draws.extend(
                (0..=pauses)
                    .map_while(|pauses| landing.checked_sub(PAUSE * pauses))
                    .take_while(|&at| at > window.opens)
                    .filter(|&at| at <= window.closes),
            );
        }
        draws.sort_unstable();
        draws.dedup();
        draws
    }

    /// How long everything from the landing `next` on waits, after a draw at
    /// `drawn`.
    fn rest(&mut self, next: usize, drawn: Instant) -> Duration {
        let Some(&since) = self.landings.get(next) else {
            return Duration::ZERO;
        };
        if let Some(&waiting) = self.known.get(&(next, drawn)) {
            return waiting;
        }
        let first = Aboard {
            since,
            count: NonZeroU32::MIN,
        };
        let window = Window::new(since, since, self.fallback, Some(drawn));
        let waiting = self.best(first, next + 1, window).waiting;
        self.known.insert((next, drawn), waiting);
        waiting
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use proptest::prelude::*;

    const FALLBACK: Span = Span(Duration::from_millis(50));

    fn milliseconds(milliseconds: u64) -> Span {
        Span(Duration::from_millis(milliseconds))
    }

    /// The least that a prompt and `landings`, in order, can wait in all, in
    /// milliseconds, out of every millisecond each draw could be at.
    pub fn least_waiting(fallback: u64, landings: &[u64]) -> u64 {
        fn draw(
            fallback: u64,
            landings: &[u64],
            [waiting, earliest, latest]: [u64; 3],
            known: &mut HashMap<(usize, u64), u64>,
        ) -> u64 {
            let draws = (earliest..=latest).map(|at| {
                let (drawn, rest) = landings.split_at(landings.partition_point(|&it| it <= at));
                let waited = at - waiting + drawn.iter().map(|it| at - it).sum::<u64>();
                let Some((&since, later)) = rest.split_first() else {
                    return waited;
                };
                let after = known.get(&(rest.len(), at)).copied().unwrap_or_else(|| {
                    let earliest = since.max(at + 100);
                    let window = [since, earliest, earliest.max(since + fallback)];
                    draw(fallback, later, window, known)
                });
                known.insert((rest.len(), at), after);
                waited + after
            });
            draws.min().expect("a draw")
        }
        draw(fallback, landings, [0, 0, fallback], &mut HashMap::new())
    }

    /// When a bus that set off at 0 leaves, in milliseconds, with the prompt
    /// and `quick` changes that landed `now` aboard, and the rest expected at
    /// `took`.
    fn leaves(quick: usize, now: u64, took: &[u64]) -> u128 {
        let start = Instant::now();
        let mut bus = Bus::new(start, FALLBACK);
        let now = start + milliseconds(now);
        (0..quick).for_each(|_| bus.board(now));
        let rendering = took.iter().map(|&took| Rendering {
            since: start,
            estimate: Some(Estimate::Changed(milliseconds(took))),
        });
        (bus.departure(now, rendering).unwrap() - start).as_millis()
    }

    #[test]
    fn the_first_paint_waits_for_what_is_nearly_done_and_nothing_else() {
        assert_eq!(20, leaves(3, 10, &[15, 20]), "drawn whole");
        assert_eq!(10, leaves(3, 10, &[120, 130, 145]), "these take too long");
        assert_eq!(15, leaves(3, 10, &[15, 130]), "only the one nearly done");
    }

    #[test]
    fn a_draw_makes_way_for_one_a_pause_later() {
        // Drawn at once, the next could wait until 105 at most.
        assert_eq!(6, leaves(0, 0, &[55, 106]));
    }

    #[test]
    fn a_bus_leaves_no_sooner_than_a_pause_after_the_last_draw() {
        let start = Instant::now();
        let later = start + milliseconds(5);
        let mut bus = Bus::new(start, FALLBACK);
        assert_eq!(Some(later), bus.departure(later, []), "nothing to wait for");

        bus.leave();
        bus.drew(later);
        assert_eq!(None, bus.departure(later, []), "nothing aboard");
        bus.board(later + milliseconds(1));
        assert_eq!(Some(later + PAUSE), bus.departure(later, []));
        let after = later + PAUSE + milliseconds(7);
        assert_eq!(Some(after), bus.departure(after, []));
    }

    #[test]
    fn what_cannot_be_predicted_is_waited_for_as_long_as_a_bus_waits() {
        let start = Instant::now();
        let now = start + milliseconds(20);
        let bus = Bus::new(start, FALLBACK);
        let rendering = |estimate| {
            [Rendering {
                since: start,
                estimate,
            }]
        };
        let changed = |took| Some(Estimate::Changed(milliseconds(took)));

        let full = Some(start + FALLBACK);
        assert_eq!(full, bus.departure(now, rendering(None)), "never measured");
        assert_eq!(full, bus.departure(now, rendering(changed(10))), "late");
        assert_eq!(
            Some(now),
            bus.departure(now, rendering(Some(Estimate::Unchanged(milliseconds(10))))),
            "it changes nothing"
        );
    }

    #[test]
    fn one_slow_prompt_moves_an_estimate_without_replacing_it() {
        let measured = Estimate::after(
            Some(Estimate::Changed(milliseconds(40))),
            Estimate::Changed(milliseconds(440)),
        );

        assert_eq!(Estimate::Changed(milliseconds(140)), measured);
        assert_eq!(
            Estimate::Changed(milliseconds(440)),
            Estimate::after(
                Some(Estimate::Unchanged(milliseconds(40))),
                Estimate::Changed(milliseconds(440))
            ),
            "a module that changes the prompt again is measured afresh"
        );
    }

    fn any_span() -> impl Strategy<Value = Span> {
        any::<u64>().prop_map(|nanoseconds| Span::from(Duration::from_nanos(nanoseconds)))
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(64))]

        /// Drawing at every other millisecond there is finds nothing better.
        #[test]
        fn nothing_waits_less_than_what_is_planned(
            mut landings in prop::collection::vec(1_u64..400, 0..9),
            fallback in 0_u64..250,
        ) {
            let now = Instant::now();
            let expected = landings.iter().map(|&it| now + milliseconds(it)).collect();
            let window = Window::new(now, now, milliseconds(fallback), None);
            let prompt = Aboard { since: now, count: NonZeroU32::MIN };
            let planned = Planner::new(milliseconds(fallback), expected).best(prompt, 0, window);

            landings.sort_unstable();
            prop_assert_eq!(u128::from(least_waiting(fallback, &landings)), planned.waiting.as_millis());
        }

        /// Any duration a module can take or a configuration can hold is
        /// planned with, and the order modules come in does not matter.
        #[test]
        fn planning_works_for_any_duration_in_any_order(
            took in prop::collection::vec(any_span(), 0..12),
            fallback in any_span(),
        ) {
            let now = Instant::now();
            let bus = Bus::new(now, fallback);
            let mut modules: Vec<_> = took
                .into_iter()
                .map(|took| Rendering { since: now, estimate: Some(Estimate::Changed(took)) })
                .collect();
            let leaves = bus.departure(now, modules.iter().copied()).unwrap();
            prop_assert!((now..=now + fallback).contains(&leaves));
            modules.reverse();
            prop_assert_eq!(Some(leaves), bus.departure(now, modules));
        }

        /// Blending any two durations never overflows, and lands between them.
        #[test]
        fn an_estimate_blends_between_the_last_and_the_new(
            previous in any_span(),
            measured in any_span(),
        ) {
            let Estimate::Changed(blended) = Estimate::after(
                Some(Estimate::Changed(previous)),
                Estimate::Changed(measured),
            ) else {
                unreachable!("two durations blend into one")
            };
            prop_assert!((previous.min(measured)..=previous.max(measured)).contains(&blended));
        }
    }
}
