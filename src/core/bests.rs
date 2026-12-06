//! Personal bests: the fastest result per configuration, and the rules for
//! which results count.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::typing_test::TestStats;

/// Tests shorter than this are too short for their speed to mean anything.
pub const MIN_RECORDED_MS: f64 = 1000.0;

/// The best result recorded for one configuration.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersonalBest {
    pub wpm: f64,
    pub raw_wpm: f64,
    pub accuracy: f64,
    /// When the result was set, as Unix epoch milliseconds.
    pub timestamp: f64,
}

impl PersonalBest {
    /// Whether every number is finite, as anything read back from disk must
    /// be before it is trusted.
    pub fn is_valid(&self) -> bool {
        [self.wpm, self.raw_wpm, self.accuracy, self.timestamp]
            .iter()
            .all(|v| v.is_finite())
    }
}

/// The numbers a result offers as a personal best.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Candidate {
    pub wpm: f64,
    pub raw_wpm: f64,
    pub accuracy: f64,
}

impl From<&TestStats> for Candidate {
    fn from(stats: &TestStats) -> Self {
        Self {
            wpm: stats.wpm,
            raw_wpm: stats.raw_wpm,
            accuracy: stats.accuracy,
        }
    }
}

/// What happened when a result was offered as a personal best.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PersonalBestOutcome {
    pub is_new_best: bool,
    /// The best before this result, if there was one.
    pub previous: Option<PersonalBest>,
}

/// Whether a result may count towards personal bests. Free typing has no
/// target to measure against, and a test under [`MIN_RECORDED_MS`] is noise.
pub fn is_recordable(stats: &TestStats, freeform: bool) -> bool {
    !freeform && stats.duration_ms >= MIN_RECORDED_MS
}

/// The fastest net speed per configuration label, such as `time 30`.
/// Ties go to the earlier result.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PersonalBests {
    entries: BTreeMap<String, PersonalBest>,
}

impl PersonalBests {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, label: &str) -> Option<&PersonalBest> {
        self.entries.get(label)
    }

    /// Every best, ordered by label.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &PersonalBest)> {
        self.entries
            .iter()
            .map(|(label, best)| (label.as_str(), best))
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Records `candidate` under `label`, stamped with `timestamp`, if it is
    /// strictly faster than the current best.
    pub fn submit(
        &mut self,
        label: &str,
        candidate: Candidate,
        timestamp: f64,
    ) -> PersonalBestOutcome {
        let previous = self.entries.get(label).copied();
        let is_new_best = previous.is_none_or(|p| candidate.wpm > p.wpm);
        if is_new_best {
            self.insert(
                label,
                PersonalBest {
                    wpm: candidate.wpm,
                    raw_wpm: candidate.raw_wpm,
                    accuracy: candidate.accuracy,
                    timestamp,
                },
            );
        }
        PersonalBestOutcome {
            is_new_best,
            previous,
        }
    }

    /// Sets the best for `label` outright, as when loading saved bests.
    /// Invalid entries are ignored.
    pub fn insert(&mut self, label: &str, best: PersonalBest) {
        if best.is_valid() {
            self.entries.insert(label.to_owned(), best);
        }
    }
}

impl<'a> FromIterator<(&'a str, PersonalBest)> for PersonalBests {
    fn from_iter<I: IntoIterator<Item = (&'a str, PersonalBest)>>(iter: I) -> Self {
        let mut bests = Self::new();
        for (label, best) in iter {
            bests.insert(label, best);
        }
        bests
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::scoring::CharBreakdown;

    fn candidate(wpm: f64) -> Candidate {
        Candidate {
            wpm,
            raw_wpm: wpm + 5.0,
            accuracy: 95.0,
        }
    }

    fn stats(duration_ms: f64) -> TestStats {
        TestStats {
            duration_ms,
            wpm: 80.0,
            raw_wpm: 90.0,
            accuracy: 97.0,
            consistency: 70.0,
            chars: CharBreakdown::default(),
            samples: Vec::new(),
        }
    }

    #[test]
    fn records_the_first_result_as_a_best() {
        let mut bests = PersonalBests::new();
        let outcome = bests.submit("time 30", candidate(80.0), 1000.0);
        assert!(outcome.is_new_best);
        assert_eq!(outcome.previous, None);
        let best = bests.get("time 30").unwrap();
        assert_eq!(
            (best.wpm, best.raw_wpm, best.timestamp),
            (80.0, 85.0, 1000.0)
        );
    }

    #[test]
    fn keeps_the_faster_result_and_reports_the_previous() {
        let mut bests = PersonalBests::new();
        bests.submit("time 30", candidate(80.0), 1.0);

        let slower = bests.submit("time 30", candidate(70.0), 2.0);
        assert!(!slower.is_new_best);
        assert_eq!(slower.previous.map(|p| p.wpm), Some(80.0));

        let tie = bests.submit("time 30", candidate(80.0), 3.0);
        assert!(!tie.is_new_best, "ties go to the earlier result");
        assert_eq!(bests.get("time 30").map(|p| p.timestamp), Some(1.0));

        let faster = bests.submit("time 30", candidate(90.0), 4.0);
        assert!(faster.is_new_best);
        assert_eq!(faster.previous.map(|p| p.wpm), Some(80.0));
        assert_eq!(bests.get("time 30").map(|p| p.wpm), Some(90.0));
    }

    #[test]
    fn keeps_bests_per_label_in_order() {
        let mut bests = PersonalBests::new();
        bests.submit("words 25", candidate(60.0), 0.0);
        bests.submit("time 30", candidate(80.0), 0.0);
        let labels: Vec<_> = bests.iter().map(|(l, _)| l).collect();
        assert_eq!(labels, ["time 30", "words 25"]);
        assert_eq!(bests.len(), 2);
        assert!(!bests.is_empty());
    }

    #[test]
    fn ignores_invalid_entries() {
        let good = PersonalBest {
            wpm: 1.0,
            raw_wpm: 2.0,
            accuracy: 3.0,
            timestamp: 4.0,
        };
        let bad = PersonalBest {
            wpm: f64::NAN,
            ..good
        };
        assert!(good.is_valid() && !bad.is_valid());
        let bests: PersonalBests = [("good", good), ("bad", bad)].into_iter().collect();
        assert_eq!(bests.len(), 1);
        assert!(bests.get("bad").is_none());
    }

    #[test]
    fn only_timed_targeted_results_are_recordable() {
        assert!(is_recordable(&stats(MIN_RECORDED_MS), false));
        assert!(!is_recordable(&stats(MIN_RECORDED_MS - 1.0), false));
        assert!(!is_recordable(&stats(60_000.0), true));
    }

    #[test]
    fn builds_a_candidate_from_stats() {
        let c = Candidate::from(&stats(5000.0));
        assert_eq!(
            c,
            Candidate {
                wpm: 80.0,
                raw_wpm: 90.0,
                accuracy: 97.0
            }
        );
    }
}
