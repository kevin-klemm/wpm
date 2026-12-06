//! Recording results as personal bests.

use crate::core::bests::{Candidate, PersonalBestOutcome, PersonalBests, is_recordable};
use crate::core::clock::WallClock;
use crate::core::ports::BestsRepository;
use crate::core::typing_test::TestStats;

/// Applies the personal best rules to finished tests and keeps the saved
/// bests up to date. The rules live in [`crate::core::bests`]; this only
/// connects them to storage and the calendar.
pub struct Records {
    repo: Box<dyn BestsRepository>,
    clock: Box<dyn WallClock>,
}

impl Records {
    pub fn new(repo: Box<dyn BestsRepository>, clock: Box<dyn WallClock>) -> Self {
        Self { repo, clock }
    }

    /// Every saved best.
    pub fn all(&self) -> PersonalBests {
        self.repo.load()
    }

    /// Offers a finished test's result under `label`. Returns `None` when
    /// the result does not count; saves only when it sets a new best.
    pub fn record(
        &self,
        label: &str,
        stats: &TestStats,
        freeform: bool,
    ) -> Option<PersonalBestOutcome> {
        if !is_recordable(stats, freeform) {
            return None;
        }
        let mut bests = self.repo.load();
        let outcome = bests.submit(label, Candidate::from(stats), self.clock.epoch_ms());
        if outcome.is_new_best {
            self.repo.save(&bests);
        }
        Some(outcome)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    use super::*;
    use crate::core::bests::MIN_RECORDED_MS;
    use crate::core::clock::ManualClock;
    use crate::core::scoring::CharBreakdown;

    /// An in-memory repository that counts saves.
    #[derive(Default)]
    struct FakeRepo {
        bests: RefCell<PersonalBests>,
        saves: Cell<usize>,
    }

    impl BestsRepository for Rc<FakeRepo> {
        fn load(&self) -> PersonalBests {
            self.bests.borrow().clone()
        }

        fn save(&self, bests: &PersonalBests) {
            *self.bests.borrow_mut() = bests.clone();
            self.saves.set(self.saves.get() + 1);
        }
    }

    fn records() -> (Records, Rc<FakeRepo>, ManualClock) {
        let repo = Rc::new(FakeRepo::default());
        let clock = ManualClock::new();
        let records = Records::new(Box::new(Rc::clone(&repo)), Box::new(clock.clone()));
        (records, repo, clock)
    }

    fn stats(wpm: f64, duration_ms: f64) -> TestStats {
        TestStats {
            duration_ms,
            wpm,
            raw_wpm: wpm,
            accuracy: 100.0,
            consistency: 100.0,
            chars: CharBreakdown::default(),
            samples: Vec::new(),
        }
    }

    #[test]
    fn saves_a_new_best_stamped_with_the_wall_clock() {
        let (records, repo, clock) = records();
        clock.advance(1234.0);
        let outcome = records.record("time 30", &stats(80.0, 30_000.0), false);
        assert_eq!(outcome.map(|o| o.is_new_best), Some(true));
        assert_eq!(repo.saves.get(), 1);
        let best = *records.all().get("time 30").unwrap();
        assert_eq!((best.wpm, best.timestamp), (80.0, 1234.0));
    }

    #[test]
    fn does_not_save_a_slower_result() {
        let (records, repo, _) = records();
        records.record("time 30", &stats(80.0, 30_000.0), false);
        let outcome = records
            .record("time 30", &stats(70.0, 30_000.0), false)
            .unwrap();
        assert!(!outcome.is_new_best);
        assert_eq!(outcome.previous.map(|p| p.wpm), Some(80.0));
        assert_eq!(repo.saves.get(), 1);
    }

    #[test]
    fn ignores_results_that_do_not_count() {
        let (records, repo, _) = records();
        assert_eq!(records.record("zen", &stats(80.0, 60_000.0), true), None);
        let short = stats(80.0, MIN_RECORDED_MS - 1.0);
        assert_eq!(records.record("time 30", &short, false), None);
        assert_eq!(repo.saves.get(), 0);
        assert!(records.all().is_empty());
    }
}
