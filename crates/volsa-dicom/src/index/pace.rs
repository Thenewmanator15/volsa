//! How often indexing says how far it has got. Each report is the whole index so far, put
//! together afresh, which costs as much as the export is large: said for every few files, the
//! reports of a large export cost more than reading it. So they are said by the clock.

use std::time::{Duration, Instant};

/// How many times as long as a report took to make must pass before the next: making them
/// then takes a fifth of the time at most, however large the export.
const TIMES_ITS_COST: u32 = 4;

/// When progress is next to be said.
#[derive(Debug, Clone, Copy)]
pub(super) struct Pace {
    /// The least time from one report to the next; `None` to say every one.
    apart: Option<Duration>,
    /// When the next is due; `None` until the first has been said.
    due: Option<Instant>,
}

impl Pace {
    /// Reports at least `apart` apart, the first at once.
    pub(super) fn apart(apart: Duration) -> Self {
        Self {
            apart: Some(apart),
            due: None,
        }
    }

    /// Every report, however close together: what the tests of the reports themselves use.
    #[cfg(test)]
    pub(super) fn every() -> Self {
        Self {
            apart: None,
            due: None,
        }
    }

    /// Whether a report is due at `now`.
    pub(super) fn is_due(&self, now: Instant) -> bool {
        self.due.is_none_or(|due| now >= due)
    }

    /// Note that a report was said, ending at `now`, having taken `took` to make and hand
    /// over. The next is due once the least time has passed, and four times what this took.
    pub(super) fn said(&mut self, now: Instant, took: Duration) {
        self.due = self
            .apart
            .map(|apart| now + apart.max(took.saturating_mul(TIMES_ITS_COST)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TENTH: Duration = Duration::from_millis(100);

    /// Shows NV-09.
    #[test]
    fn the_first_report_is_due_at_once_and_the_next_a_tenth_of_a_second_on() {
        let mut pace = Pace::apart(TENTH);
        let start = Instant::now();
        assert!(pace.is_due(start));
        pace.said(start, Duration::from_millis(1));
        assert!(!pace.is_due(start), "not again at once");
        assert!(!pace.is_due(start + Duration::from_millis(99)));
        assert!(pace.is_due(start + TENTH));
        assert!(pace.is_due(start + Duration::from_secs(5)));
    }

    /// Shows NV-09.
    #[test]
    fn a_report_that_was_slow_to_make_puts_the_next_off_four_times_as_long() {
        let mut pace = Pace::apart(TENTH);
        let start = Instant::now();
        pace.said(start, Duration::from_millis(300));
        assert!(!pace.is_due(start + Duration::from_millis(1100)));
        assert!(pace.is_due(start + Duration::from_millis(1200)));
    }

    /// Shows NV-09.
    #[test]
    fn a_pace_of_every_report_is_always_due() {
        let mut pace = Pace::every();
        let start = Instant::now();
        pace.said(start, Duration::from_secs(9));
        assert!(pace.is_due(start));
    }
}
