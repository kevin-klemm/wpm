//! Personal bests saved as JSON in a [`KeyValueStore`].

use std::collections::BTreeMap;
use std::rc::Rc;

use serde_json::Value;

use super::store::{KeyValueStore, read_json};
use crate::core::bests::{PersonalBest, PersonalBests};
use crate::core::ports::BestsRepository;

/// The key the bests are saved under: `personal-bests.json` on disk.
pub const KEY: &str = "personal-bests";

/// Saves bests as one JSON object keyed by configuration label. Reading is
/// forgiving: corrupt or invalid entries are dropped, not fatal.
pub struct JsonBestsRepository {
    store: Rc<dyn KeyValueStore>,
}

impl JsonBestsRepository {
    pub fn new(store: Rc<dyn KeyValueStore>) -> Self {
        Self { store }
    }
}

impl BestsRepository for JsonBestsRepository {
    fn load(&self) -> PersonalBests {
        let Some(Value::Object(entries)) = read_json(self.store.as_ref(), KEY) else {
            return PersonalBests::new();
        };
        let mut bests = PersonalBests::new();
        for (label, value) in entries {
            if let Ok(best) = serde_json::from_value::<PersonalBest>(value) {
                bests.insert(&label, best);
            }
        }
        bests
    }

    fn save(&self, bests: &PersonalBests) {
        let map: BTreeMap<&str, &PersonalBest> = bests.iter().collect();
        if let Ok(json) = serde_json::to_string_pretty(&map) {
            self.store.set(KEY, &json);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::bests::Candidate;
    use crate::storage::store::MemoryStore;

    fn repo() -> (JsonBestsRepository, Rc<MemoryStore>) {
        let mem = Rc::new(MemoryStore::new());
        (JsonBestsRepository::new(mem.clone()), mem)
    }

    fn candidate(wpm: f64) -> Candidate {
        Candidate {
            wpm,
            raw_wpm: wpm + 5.0,
            accuracy: 95.0,
        }
    }

    #[test]
    fn loads_nothing_when_nothing_is_saved() {
        let (repo, _) = repo();
        assert!(repo.load().is_empty());
    }

    #[test]
    fn round_trips_bests() {
        let (repo, _) = repo();
        let mut bests = PersonalBests::new();
        bests.submit("time 30", candidate(80.0), 1000.0);
        bests.submit("words 25", candidate(60.0), 2000.0);
        repo.save(&bests);
        assert_eq!(repo.load(), bests);
    }

    #[test]
    fn saves_the_webtype_compatible_format() {
        let (repo, mem) = repo();
        let mut bests = PersonalBests::new();
        bests.submit("time 30", candidate(80.0), 1000.0);
        repo.save(&bests);
        let json: Value = serde_json::from_str(&mem.get(KEY).unwrap()).unwrap();
        assert_eq!(
            json,
            serde_json::json!({
                "time 30": {"wpm": 80.0, "rawWpm": 85.0, "accuracy": 95.0, "timestamp": 1000.0}
            })
        );
    }

    #[test]
    fn stores_speeds_exactly() {
        let (repo, _) = repo();
        // Values like this read back one ULP low without exact float parsing,
        // which would let an equal score count as a new best.
        let wpm = 2800.0 / 15.0;
        let mut bests = PersonalBests::new();
        bests.submit("words 10", candidate(wpm), 0.0);
        repo.save(&bests);
        let mut loaded = repo.load();
        assert_eq!(loaded.get("words 10").map(|b| b.wpm), Some(wpm));
        assert!(!loaded.submit("words 10", candidate(wpm), 1.0).is_new_best);
    }

    #[test]
    fn drops_corrupt_entries() {
        let (repo, mem) = repo();
        mem.set(
            KEY,
            r#"{"good": {"wpm": 1, "rawWpm": 2, "accuracy": 3, "timestamp": 4},
                "bad": {"wpm": "fast"}, "worse": 7}"#,
        );
        let labels: Vec<_> = repo.load().iter().map(|(l, _)| l.to_owned()).collect();
        assert_eq!(labels, ["good"]);
    }

    #[test]
    fn ignores_data_of_the_wrong_shape() {
        let (repo, mem) = repo();
        for junk in ["[]", "42", "{not json"] {
            mem.set(KEY, junk);
            assert!(repo.load().is_empty(), "{junk}");
        }
    }
}
