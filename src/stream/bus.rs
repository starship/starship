//! When a streamed prompt is drawn.
//!
//! Each change a module makes to the prompt boards a bus, which draws
//! everything aboard when it leaves; the prompt itself boards at the start.
//! While modules still render, the bus waits a fallback after its first
//! change boarded, so that what lands close together is drawn together.

use std::ops::Add;
use std::time::{Duration, Instant};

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

/// The changes waiting to be drawn.
pub struct Bus {
    fallback: Span,
    /// When what is aboard longest boarded, if anything is.
    aboard: Option<Instant>,
}

impl Bus {
    /// The bus of a stream started at `start`, with the prompt itself aboard.
    pub fn new(start: Instant, fallback: Span) -> Self {
        Self {
            fallback,
            aboard: Some(start),
        }
    }

    /// A change boards at `now`.
    pub fn board(&mut self, now: Instant) {
        self.aboard.get_or_insert(now);
    }

    pub const fn is_empty(&self) -> bool {
        self.aboard.is_none()
    }

    /// The bus leaves, and what was aboard is drawn.
    pub const fn leave(&mut self) {
        self.aboard = None;
    }

    /// When the bus leaves, if anything is aboard: a fallback after it first
    /// boarded while modules are `rendering`, and otherwise now.
    pub fn departure(&self, now: Instant, rendering: bool) -> Option<Instant> {
        let since = self.aboard?;
        Some(if rendering {
            since + self.fallback
        } else {
            now
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn any_fallback_a_configuration_can_hold_is_waited_for() {
        let start = Instant::now();
        let bus = Bus::new(start, Duration::from_millis(u64::MAX).into());
        assert_eq!(Some(start + Span::MAX), bus.departure(start, true));
    }
}
