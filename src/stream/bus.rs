//! When a streamed prompt is drawn.
//!
//! Each change a module makes to the prompt boards a bus, which draws
//! everything aboard when it leaves; the prompt itself boards at the start.
//! While modules still render, the bus waits a fallback after its first
//! change boarded, so that what lands close together is drawn together. It
//! never leaves within a pause of the last draw, as that would flash.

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

/// The changes waiting to be drawn.
pub struct Bus {
    fallback: Span,
    /// When what is aboard longest boarded, if anything is.
    aboard: Option<Instant>,
    /// When the prompt was last drawn, if it has been.
    drawn: Option<Instant>,
}

impl Bus {
    /// The bus of a stream started at `start`, with the prompt itself aboard.
    pub fn new(start: Instant, fallback: Span) -> Self {
        Self {
            fallback,
            aboard: Some(start),
            drawn: None,
        }
    }

    /// A change boards at `now`.
    pub fn board(&mut self, now: Instant) {
        self.aboard.get_or_insert(now);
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

    /// When the bus leaves, if anything is aboard: a fallback after it first
    /// boarded while modules are `rendering`, and otherwise now, but no sooner
    /// than a pause after the last draw.
    pub fn departure(&self, now: Instant, rendering: bool) -> Option<Instant> {
        let since = self.aboard?;
        let leaves = if rendering {
            since + self.fallback
        } else {
            now
        };
        Some(self.drawn.map_or(leaves, |drawn| leaves.max(drawn + PAUSE)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    const FALLBACK: Span = Span(Duration::from_millis(50));

    #[test]
    fn a_bus_waits_a_fallback_for_what_still_renders() {
        let start = Instant::now();
        let later = start + Duration::from_millis(5);
        let mut bus = Bus::new(start, FALLBACK);

        assert_eq!(Some(start + FALLBACK), bus.departure(later, true));
        assert_eq!(
            Some(later),
            bus.departure(later, false),
            "nothing to wait for"
        );
        bus.leave();
        assert_eq!(None, bus.departure(later, true), "nothing aboard");
        bus.board(later);
        bus.board(later + FALLBACK);
        assert_eq!(Some(later + FALLBACK), bus.departure(later, true));
    }

    #[test]
    fn a_bus_leaves_no_sooner_than_a_pause_after_the_last_draw() {
        let start = Instant::now();
        let later = start + milliseconds(5);
        let mut bus = Bus::new(start, FALLBACK);
        assert_eq!(
            Some(later),
            bus.departure(later, false),
            "nothing to wait for"
        );

        bus.leave();
        bus.drew(later);
        assert_eq!(None, bus.departure(later, false), "nothing aboard");
        bus.board(later + milliseconds(1));
        assert_eq!(Some(later + PAUSE), bus.departure(later, false));
        let after = later + PAUSE + milliseconds(7);
        assert_eq!(Some(after), bus.departure(after, false));
    }

    #[test]
    fn any_fallback_a_configuration_can_hold_is_waited_for() {
        let start = Instant::now();
        let bus = Bus::new(start, Duration::from_millis(u64::MAX).into());
        assert_eq!(Some(start + Span::MAX), bus.departure(start, true));
    }

    fn milliseconds(milliseconds: u64) -> Span {
        Span(Duration::from_millis(milliseconds))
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

    /// Any duration at all, as a module could take or a shell could report.
    fn any_span() -> impl Strategy<Value = Span> {
        any::<u64>().prop_map(|nanoseconds| Span::from(Duration::from_nanos(nanoseconds)))
    }

    proptest! {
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
