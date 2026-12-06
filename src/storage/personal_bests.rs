//! The fastest result per configuration.

use std::collections::BTreeMap;
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use super::store::{KeyValueStore, read_json};

const KEY: &str = "personal-bests";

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
    fn is_valid(&self) -> bool {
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

/// What happened when a result was offered as a personal best.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PersonalBestOutcome {
    pub is_new_best: bool,
    /// The best before this result, if there was one.
    pub previous: Option<PersonalBest>,
}

/// Keeps the fastest net speed per configuration label, such as `time 30`.
/// Ties go to the earlier result.
pub struct PersonalBestStore {
    store: Rc<dyn KeyValueStore>,
    now: Box<dyn Fn() -> f64>,
}

impl PersonalBestStore {
    /// A store stamping results with the system time.
    pub fn new(store: Rc<dyn KeyValueStore>) -> Self {
        Self::with_clock(store, Box::new(epoch_ms))
    }

    /// A store stamping results with `now`, in epoch milliseconds.
    pub fn with_clock(store: Rc<dyn KeyValueStore>, now: Box<dyn Fn() -> f64>) -> Self {
        Self { store, now }
    }

    pub fn get(&self, label: &str) -> Option<PersonalBest> {
        self.all().remove(label)
    }

    /// Records `candidate` under `label` if it beats the current best.
    pub fn submit(&self, label: &str, candidate: Candidate) -> PersonalBestOutcome {
        let mut bests = self.all();
        let previous = bests.get(label).copied();
        let is_new_best = previous.is_none_or(|p| candidate.wpm > p.wpm);
        if is_new_best {
            let best = PersonalBest {
                wpm: candidate.wpm,
                raw_wpm: candidate.raw_wpm,
                accuracy: candidate.accuracy,
                timestamp: (self.now)(),
            };
            bests.insert(label.to_owned(), best);
            if let Ok(json) = serde_json::to_string_pretty(&bests) {
                self.store.set(KEY, &json);
            }
        }
        PersonalBestOutcome {
            is_new_best,
            previous,
        }
    }

    /// Every recorded best, keyed by label. Corrupt entries are dropped.
    pub fn all(&self) -> BTreeMap<String, PersonalBest> {
        let Some(serde_json::Value::Object(entries)) = read_json(self.store.as_ref(), KEY) else {
            return BTreeMap::new();
        };
        entries
            .into_iter()
            .filter_map(|(label, value)| {
                serde_json::from_value::<PersonalBest>(value)
                    .ok()
                    .filter(PersonalBest::is_valid)
                    .map(|best| (label, best))
            })
            .collect()
    }

    pub fn clear(&self) {
        self.store.remove(KEY);
    }
}

fn epoch_ms() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64() * 1000.0)
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::store::MemoryStore;

    fn store() -> (PersonalBestStore, Rc<MemoryStore>) {
        let mem = Rc::new(MemoryStore::new());
        let bests = PersonalBestStore::with_clock(mem.clone(), Box::new(|| 1000.0));
        (bests, mem)
    }

    fn candidate(wpm: f64) -> Candidate {
        Candidate {
            wpm,
            raw_wpm: wpm + 5.0,
            accuracy: 95.0,
        }
    }

    #[test]
    fn records_the_first_result_as_a_best() {
        let (bests, _) = store();
        let outcome = bests.submit("time 30", candidate(80.0));
        assert!(outcome.is_new_best);
        assert_eq!(outcome.previous, None);
        let best = bests.get("time 30").unwrap();
        assert_eq!(best.wpm, 80.0);
        assert_eq!(best.timestamp, 1000.0);
    }

    #[test]
    fn keeps_the_faster_result_and_reports_the_previous() {
        let (bests, _) = store();
        bests.submit("time 30", candidate(80.0));
        let slower = bests.submit("time 30", candidate(70.0));
        assert!(!slower.is_new_best);
        assert_eq!(slower.previous.map(|p| p.wpm), Some(80.0));
        let tie = bests.submit("time 30", candidate(80.0));
        assert!(!tie.is_new_best);
        let faster = bests.submit("time 30", candidate(90.0));
        assert!(faster.is_new_best);
        assert_eq!(faster.previous.map(|p| p.wpm), Some(80.0));
        assert_eq!(bests.get("time 30").map(|p| p.wpm), Some(90.0));
    }

    #[test]
    fn keeps_bests_per_label() {
        let (bests, _) = store();
        bests.submit("time 30", candidate(80.0));
        bests.submit("words 25", candidate(60.0));
        let labels: Vec<_> = bests.all().into_keys().collect();
        assert_eq!(labels, ["time 30", "words 25"]);
    }

    #[test]
    fn drops_corrupt_entries() {
        let (bests, mem) = store();
        mem.set(
            KEY,
            r#"{"good": {"wpm": 1, "rawWpm": 2, "accuracy": 3, "timestamp": 4},
                "bad": {"wpm": "fast"}, "worse": 7}"#,
        );
        let labels: Vec<_> = bests.all().into_keys().collect();
        assert_eq!(labels, ["good"]);
        mem.set(KEY, "[]");
        assert!(bests.all().is_empty());
    }

    #[test]
    fn stores_speeds_exactly_so_an_equal_score_is_not_a_new_best() {
        let (bests, _) = store();
        // Values like this read back one ULP low without exact float parsing.
        let wpm = 2800.0 / 15.0;
        bests.submit("words 10", candidate(wpm));
        assert_eq!(bests.get("words 10").map(|b| b.wpm), Some(wpm));
        assert!(!bests.submit("words 10", candidate(wpm)).is_new_best);
    }

    #[test]
    fn clears_everything() {
        let (bests, _) = store();
        bests.submit("zen", candidate(10.0));
        bests.clear();
        assert!(bests.all().is_empty());
    }
}
