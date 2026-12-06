//! Test settings saved as JSON in a [`KeyValueStore`].

use std::rc::Rc;

use super::store::{KeyValueStore, read_json};
use crate::core::ports::SettingsStore;
use crate::core::settings::TestSettings;

/// The key the settings are saved under: `settings.json` on disk.
pub const KEY: &str = "settings";

/// Saves [`TestSettings`] as JSON. Loading repairs anything missing or
/// malformed with defaults.
pub struct JsonSettingsStore {
    store: Rc<dyn KeyValueStore>,
}

impl JsonSettingsStore {
    pub fn new(store: Rc<dyn KeyValueStore>) -> Self {
        Self { store }
    }
}

impl SettingsStore for JsonSettingsStore {
    fn load(&self) -> TestSettings {
        read_json(self.store.as_ref(), KEY)
            .map(|v| TestSettings::normalize(&v))
            .unwrap_or_default()
    }

    fn save(&self, settings: &TestSettings) {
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
        let repo = JsonSettingsStore::new(Rc::new(MemoryStore::new()));
        assert_eq!(repo.load(), TestSettings::default());
    }

    #[test]
    fn round_trips_settings() {
        let repo = JsonSettingsStore::new(Rc::new(MemoryStore::new()));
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
        let loaded = JsonSettingsStore::new(store).load();
        assert_eq!(loaded.mode, Mode::Zen);
        assert_eq!(loaded.seconds, TestSettings::default().seconds);
    }

    #[test]
    fn ignores_unreadable_settings() {
        let store = Rc::new(MemoryStore::new());
        store.set(KEY, "{oops");
        assert_eq!(
            JsonSettingsStore::new(store).load(),
            TestSettings::default()
        );
    }
}
