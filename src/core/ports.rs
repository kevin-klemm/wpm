//! The interfaces the application depends on, implemented elsewhere.
//!
//! The controller in [`crate::app`] is written against these traits rather
//! than against the factory or the JSON files, so it can be driven with
//! in-memory fakes and the implementations can change without touching it.

use super::bests::PersonalBests;
use super::factory::PreparedTest;
use super::settings::TestSettings;

/// Builds tests from settings. Implemented by
/// [`TestFactory`](super::factory::TestFactory).
pub trait TestProvider {
    /// A new test with freshly generated text.
    fn create(&mut self, settings: TestSettings) -> PreparedTest;
    /// A new test over exactly the same text as `previous`.
    fn repeat(&mut self, previous: &PreparedTest) -> PreparedTest;
}

/// Loads and saves the test configuration.
pub trait SettingsStore {
    /// The saved settings, or defaults if there are none.
    fn load(&self) -> TestSettings;
    fn save(&self, settings: &TestSettings);
}

/// Loads and saves personal bests.
pub trait BestsRepository {
    /// The saved bests, or none if nothing valid is saved.
    fn load(&self) -> PersonalBests;
    fn save(&self, bests: &PersonalBests);
}
