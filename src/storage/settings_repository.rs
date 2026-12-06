//! Persists the test configuration between sessions.

use std::rc::Rc;

use super::store::{KeyValueStore, read_json};
use crate::core::settings::TestSettings;

const KEY: &str = "settings";

/// Loads and saves [`TestSettings`].
pub struct SettingsRepository {
    store: Rc<dyn KeyValueStore>,
}

impl SettingsRepository {
    pub fn new(store: Rc<dyn KeyValueStore>) -> Self {
        Self { store }
    }

    /// The saved settings, with defaults for anything missing or malformed.
    pub fn load(&self) -> TestSettings {
        read_json(self.store.as_ref(), KEY)
            .map(|v| TestSettings::normalize(&v))
            .unwrap_or_default()
    }

    pub fn save(&self, settings: &TestSettings) {
        if let Ok(json) = serde_json::to_string_pretty(settings) {
            self.store.set(KEY, &json);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::settings::Mode;
    use crate::storage::store::MemoryStore;

    #[test]
    fn loads_defaults_when_nothing_is_saved() {
        let repo = SettingsRepository::new(Rc::new(MemoryStore::new()));
        assert_eq!(repo.load(), TestSettings::default());
    }

    #[test]
    fn round_trips_settings() {
        let repo = SettingsRepository::new(Rc::new(MemoryStore::new()));
        let s = TestSettings {
            mode: Mode::Words,
            numbers: true,
            ..TestSettings::default()
        };
        repo.save(&s);
        assert_eq!(repo.load(), s);
    }

    #[test]
    fn repairs_corrupt_settings() {
        let store = Rc::new(MemoryStore::new());
        store.set(KEY, r#"{"mode": "zen", "seconds": "lots"}"#);
        let loaded = SettingsRepository::new(store).load();
        assert_eq!(loaded.mode, Mode::Zen);
        assert_eq!(loaded.seconds, TestSettings::default().seconds);
    }
}
