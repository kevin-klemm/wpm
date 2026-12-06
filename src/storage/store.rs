//! Minimal string storage, so persistence can be swapped out in tests.

use std::cell::RefCell;
use std::collections::HashMap;
use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::Value;

/// String storage keyed by name.
///
/// Persistence is best-effort: losing a saved preference must never break a
/// test, so implementations swallow write failures and reads fall back to
/// "nothing stored".
pub trait KeyValueStore {
    fn get(&self, key: &str) -> Option<String>;
    fn set(&self, key: &str, value: &str);
    fn remove(&self, key: &str);
}

/// An in-memory store, for tests and when no config directory is available.
#[derive(Debug, Default)]
pub struct MemoryStore {
    data: RefCell<HashMap<String, String>>,
}

impl MemoryStore {
    pub fn new() -> Self {
        Self::default()
    }
}

impl KeyValueStore for MemoryStore {
    fn get(&self, key: &str) -> Option<String> {
        self.data.borrow().get(key).cloned()
    }

    fn set(&self, key: &str, value: &str) {
        self.data
            .borrow_mut()
            .insert(key.to_owned(), value.to_owned());
    }

    fn remove(&self, key: &str) {
        self.data.borrow_mut().remove(key);
    }
}

/// One JSON file per key in a directory, such as `~/.config/wpm/settings.json`.
#[derive(Debug, Clone)]
pub struct FileStore {
    dir: PathBuf,
}

impl FileStore {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    /// The directory the files live in.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// The default location: `$XDG_CONFIG_HOME/wpm`, else `~/.config/wpm`,
    /// else `%APPDATA%\wpm` on Windows. `None` if none of those is known.
    pub fn default_dir() -> Option<PathBuf> {
        Self::dir_from(|name| env::var_os(name).map(PathBuf::from))
    }

    fn dir_from(var: impl Fn(&str) -> Option<PathBuf>) -> Option<PathBuf> {
        let absolute = |name: &str| var(name).filter(|p| p.is_absolute());
        absolute("XDG_CONFIG_HOME")
            .or_else(|| absolute("HOME").map(|home| home.join(".config")))
            .or_else(|| absolute("APPDATA"))
            .map(|base| base.join("wpm"))
    }

    fn path(&self, key: &str) -> PathBuf {
        debug_assert!(
            key.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'),
            "store keys must be safe file names: {key}"
        );
        self.dir.join(format!("{key}.json"))
    }

    /// Writes through a temporary file and a rename, so a crash mid-write
    /// never leaves a truncated file behind.
    fn write(&self, key: &str, value: &str) -> io::Result<()> {
        fs::create_dir_all(&self.dir)?;
        let path = self.path(key);
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, value)?;
        fs::rename(&tmp, &path)
    }
}

impl KeyValueStore for FileStore {
    fn get(&self, key: &str) -> Option<String> {
        fs::read_to_string(self.path(key)).ok()
    }

    fn set(&self, key: &str, value: &str) {
        // Persistence is best-effort; see the trait documentation.
        let _ = self.write(key, value);
    }

    fn remove(&self, key: &str) {
        let _ = fs::remove_file(self.path(key));
    }
}

/// Reads and parses a JSON value, or `None` if absent or corrupt.
pub fn read_json(store: &dyn KeyValueStore, key: &str) -> Option<Value> {
    serde_json::from_str(&store.get(key)?).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_store_round_trips() {
        let store = MemoryStore::new();
        assert_eq!(store.get("k"), None);
        store.set("k", "v");
        assert_eq!(store.get("k").as_deref(), Some("v"));
        store.remove("k");
        assert_eq!(store.get("k"), None);
    }

    #[test]
    fn file_store_round_trips_and_creates_its_directory() {
        let tmp = tempfile::tempdir().unwrap();
        let store = FileStore::new(tmp.path().join("nested").join("wpm"));
        assert_eq!(store.get("settings"), None);
        store.set("settings", "{}");
        assert_eq!(store.get("settings").as_deref(), Some("{}"));
        assert!(store.dir().join("settings.json").is_file());
        assert!(!store.dir().join("settings.json.tmp").exists());
        store.remove("settings");
        assert_eq!(store.get("settings"), None);
    }

    #[test]
    fn file_store_swallows_write_failures() {
        let tmp = tempfile::tempdir().unwrap();
        let blocker = tmp.path().join("file");
        fs::write(&blocker, "").unwrap();
        // The "directory" is a file, so every write fails.
        let store = FileStore::new(blocker.join("wpm"));
        store.set("settings", "{}");
        assert_eq!(store.get("settings"), None);
    }

    #[test]
    fn default_dir_prefers_xdg_then_home_then_appdata() {
        fn env(pairs: &[(&str, PathBuf)]) -> impl Fn(&str) -> Option<PathBuf> + use<> {
            let map: HashMap<String, PathBuf> = pairs
                .iter()
                .map(|(k, v)| ((*k).to_owned(), v.clone()))
                .collect();
            move |name| map.get(name).cloned()
        }
        let root = PathBuf::from(if cfg!(windows) { "C:\\" } else { "/" });
        let (xdg, home, appdata) = (root.join("xdg"), root.join("home"), root.join("appdata"));

        let all = env(&[
            ("XDG_CONFIG_HOME", xdg.clone()),
            ("HOME", home.clone()),
            ("APPDATA", appdata.clone()),
        ]);
        assert_eq!(FileStore::dir_from(all), Some(xdg.join("wpm")));

        let no_xdg = env(&[("HOME", home.clone()), ("APPDATA", appdata.clone())]);
        assert_eq!(
            FileStore::dir_from(no_xdg),
            Some(home.join(".config").join("wpm"))
        );

        let windows = env(&[("HOME", "relative".into()), ("APPDATA", appdata.clone())]);
        assert_eq!(FileStore::dir_from(windows), Some(appdata.join("wpm")));

        assert_eq!(FileStore::dir_from(env(&[])), None);
    }

    #[test]
    fn read_json_ignores_corrupt_data() {
        let store = MemoryStore::new();
        assert_eq!(read_json(&store, "k"), None);
        store.set("k", "{not json");
        assert_eq!(read_json(&store, "k"), None);
        store.set("k", "[1]");
        assert_eq!(read_json(&store, "k"), Some(serde_json::json!([1])));
    }
}
