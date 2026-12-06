//! The session controller: turns [`Command`]s into test state, moves between
//! screens and records results.
//!
//! It performs no terminal I/O and depends only on the interfaces in
//! [`crate::core::ports`], so a whole session can be driven from tests with
//! a manual clock and in-memory storage.

mod records;
mod screen;

pub use records::Records;
pub use screen::{BestsModel, Phase, ResultModel, Screen};

use crate::core::clock::WallClock;
use crate::core::factory::PreparedTest;
use crate::core::ports::{BestsRepository, SettingsStore, TestProvider};
use crate::core::settings::{SettingChange, TestSettings};
use crate::core::typing_test::TypingTest;

/// What the user asked for, independent of which key they pressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Type(char),
    Backspace,
    DeleteWord,
    /// A new test with new text.
    Restart,
    /// The last test again, over the same text. Results screen only.
    Repeat,
    /// Ends a free-typing session; otherwise starts a new test.
    End,
    /// Changes the settings and starts a new test. Only between tests, so a
    /// stray arrow key cannot throw a test away.
    Change(SettingChange),
    /// Opens the personal bests table, or closes it and goes back to where
    /// it was opened from. Ignored while a test is running.
    ToggleBests,
    /// Moves the selection in the personal bests table.
    Move(isize),
    Quit,
}

/// The services the controller depends on, as interfaces.
pub struct Services {
    pub tests: Box<dyn TestProvider>,
    pub settings: Box<dyn SettingsStore>,
    pub bests: Box<dyn BestsRepository>,
    pub wall_clock: Box<dyn WallClock>,
}

/// One session of typing tests.
pub struct App {
    tests: Box<dyn TestProvider>,
    settings_store: Box<dyn SettingsStore>,
    records: Records,
    settings: TestSettings,
    current: PreparedTest,
    screen: Screen,
    generation: u64,
    quit: bool,
}

impl App {
    /// A session starting with a test built from `settings`.
    pub fn new(services: Services, settings: TestSettings) -> Self {
        let Services {
            mut tests,
            settings: settings_store,
            bests,
            wall_clock,
        } = services;
        let current = tests.create(settings);
        Self {
            tests,
            settings_store,
            records: Records::new(bests, wall_clock),
            settings,
            current,
            screen: Screen::Test,
            generation: 0,
            quit: false,
        }
    }

    pub fn screen(&self) -> &Screen {
        &self.screen
    }

    pub fn phase(&self) -> Phase {
        self.screen.phase()
    }

    pub fn settings(&self) -> &TestSettings {
        &self.settings
    }

    /// The test in progress, or the one just finished.
    pub fn test(&self) -> &TypingTest {
        &self.current.test
    }

    pub fn prepared(&self) -> &PreparedTest {
        &self.current
    }

    /// The last result, while the results screen is showing.
    pub fn result(&self) -> Option<&ResultModel> {
        match &self.screen {
            Screen::Result(model) => Some(model),
            _ => None,
        }
    }

    /// The personal bests table, while it is showing.
    pub fn bests(&self) -> Option<&BestsModel> {
        match &self.screen {
            Screen::Bests { view, .. } => Some(view),
            _ => None,
        }
    }

    /// Changes whenever a new test starts, so views can reset their state.
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// Whether a test is under way and the clock is running.
    pub fn is_running(&self) -> bool {
        self.screen == Screen::Test && self.current.test.is_started()
    }

    pub fn should_quit(&self) -> bool {
        self.quit
    }

    pub fn dispatch(&mut self, command: Command) {
        match command {
            Command::Quit => self.quit = true,
            Command::Restart => self.new_test(),
            Command::Repeat => {
                if self.phase() == Phase::Result {
                    self.repeat_test();
                }
            }
            Command::Change(change) => self.change_settings(change),
            Command::ToggleBests => self.toggle_bests(),
            Command::Move(step) => {
                if let Screen::Bests { view, .. } = &mut self.screen {
                    view.move_by(step);
                }
            }
            Command::End => self.end(),
            Command::Type(c) => self.edit(|t| t.type_char(c)),
            Command::Backspace => self.edit(TypingTest::backspace),
            Command::DeleteWord => self.edit(TypingTest::delete_word),
        }
    }

    /// Advances the clock-driven parts of a test: speed samples and the end
    /// of a timed test. Call it regularly.
    pub fn tick(&mut self) {
        if self.phase() != Phase::Test {
            return;
        }
        self.current.test.tick();
        self.finish_if_done();
    }

    fn edit(&mut self, f: impl FnOnce(&mut TypingTest)) {
        if self.phase() != Phase::Test {
            return;
        }
        f(&mut self.current.test);
        self.finish_if_done();
    }

    fn end(&mut self) {
        if self.phase() != Phase::Test {
            return;
        }
        let test = &mut self.current.test;
        if !test.is_freeform() || !test.is_started() {
            self.new_test();
            return;
        }
        test.finish();
        self.finish_if_done();
    }

    fn change_settings(&mut self, change: SettingChange) {
        let allowed = match self.phase() {
            Phase::Test => !self.is_running(),
            Phase::Result => true,
            Phase::Bests => false,
        };
        let settings = self.settings.apply(change);
        // An unchanged setting restarts nothing mid-test, but still moves
        // on from the results screen.
        if !allowed || (settings == self.settings && self.phase() == Phase::Test) {
            return;
        }
        self.settings = settings;
        self.settings_store.save(&settings);
        self.new_test();
    }

    fn toggle_bests(&mut self) {
        if self.is_running() {
            return;
        }
        let previous = std::mem::replace(&mut self.screen, Screen::Test);
        self.screen = match previous {
            Screen::Bests { back, .. } => *back,
            other => Screen::Bests {
                view: BestsModel::new(&self.records.all(), &self.settings.label()),
                back: Box::new(other),
            },
        };
    }

    fn new_test(&mut self) {
        let prepared = self.tests.create(self.settings);
        self.show_test(prepared);
    }

    fn repeat_test(&mut self) {
        let prepared = self.tests.repeat(&self.current);
        self.show_test(prepared);
    }

    fn show_test(&mut self, prepared: PreparedTest) {
        self.current = prepared;
        self.screen = Screen::Test;
        self.generation += 1;
    }

    fn finish_if_done(&mut self) {
        if !self.current.test.is_finished() {
            return;
        }
        let test = &self.current.test;
        let stats = test.stats();
        let label = self.current.settings.label();
        let personal_best = self.records.record(&label, &stats, test.is_freeform());
        self.screen = Screen::Result(ResultModel {
            label,
            stats,
            quote: self.current.quote.clone(),
            personal_best,
        });
    }
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    use super::*;
    use crate::core::bests::PersonalBests;
    use crate::core::clock::ManualClock;
    use crate::core::rules::ModeRules;
    use crate::core::settings::Mode;
    use crate::core::text::sources::FixedSource;

    /// Builds tests over a fixed list of words and counts the calls.
    struct FakeTests {
        clock: ManualClock,
        created: Rc<Cell<usize>>,
        repeated: Rc<Cell<usize>>,
    }

    impl TestProvider for FakeTests {
        fn create(&mut self, settings: TestSettings) -> PreparedTest {
            self.created.set(self.created.get() + 1);
            self.build(settings, vec!["ab".into(), "cd".into()])
        }

        fn repeat(&mut self, previous: &PreparedTest) -> PreparedTest {
            self.repeated.set(self.repeated.get() + 1);
            self.build(previous.settings, previous.test.targets())
        }
    }

    impl FakeTests {
        fn build(&self, settings: TestSettings, words: Vec<String>) -> PreparedTest {
            PreparedTest {
                settings,
                test: TypingTest::new(
                    ModeRules::for_settings(&settings),
                    Box::new(FixedSource::new(words)),
                    Rc::new(self.clock.clone()),
                ),
                quote: None,
            }
        }
    }

    /// Remembers what was saved.
    #[derive(Default)]
    struct FakeSettings {
        saved: RefCell<Vec<TestSettings>>,
    }

    impl SettingsStore for Rc<FakeSettings> {
        fn load(&self) -> TestSettings {
            self.saved.borrow().last().copied().unwrap_or_default()
        }

        fn save(&self, settings: &TestSettings) {
            self.saved.borrow_mut().push(*settings);
        }
    }

    #[derive(Default)]
    struct FakeBests {
        bests: RefCell<PersonalBests>,
    }

    impl BestsRepository for Rc<FakeBests> {
        fn load(&self) -> PersonalBests {
            self.bests.borrow().clone()
        }

        fn save(&self, bests: &PersonalBests) {
            *self.bests.borrow_mut() = bests.clone();
        }
    }

    struct Harness {
        app: App,
        clock: ManualClock,
        created: Rc<Cell<usize>>,
        repeated: Rc<Cell<usize>>,
        settings: Rc<FakeSettings>,
        bests: Rc<FakeBests>,
    }

    fn harness(mode: Mode) -> Harness {
        let clock = ManualClock::new();
        let created = Rc::new(Cell::new(0));
        let repeated = Rc::new(Cell::new(0));
        let settings = Rc::new(FakeSettings::default());
        let bests = Rc::new(FakeBests::default());
        let services = Services {
            tests: Box::new(FakeTests {
                clock: clock.clone(),
                created: Rc::clone(&created),
                repeated: Rc::clone(&repeated),
            }),
            settings: Box::new(Rc::clone(&settings)),
            bests: Box::new(Rc::clone(&bests)),
            wall_clock: Box::new(clock.clone()),
        };
        let initial = TestSettings {
            mode,
            ..TestSettings::default()
        };
        Harness {
            app: App::new(services, initial),
            clock,
            created,
            repeated,
            settings,
            bests,
        }
    }

    impl Harness {
        fn type_text(&mut self, text: &str) {
            text.chars()
                .for_each(|c| self.app.dispatch(Command::Type(c)));
        }

        /// Finishes the two-word test over `ms` milliseconds.
        fn finish(&mut self, ms: f64) {
            self.type_text("ab ");
            self.clock.advance(ms);
            self.type_text("cd");
        }
    }

    #[test]
    fn starts_on_a_fresh_test() {
        let h = harness(Mode::Words);
        assert_eq!(h.app.screen(), &Screen::Test);
        assert_eq!(h.created.get(), 1);
        assert!(!h.app.is_running());
        assert!(h.app.result().is_none() && h.app.bests().is_none());
    }

    #[test]
    fn finishing_shows_the_result_and_records_a_best() {
        let mut h = harness(Mode::Words);
        h.finish(2000.0);
        let result = h.app.result().expect("results screen");
        assert_eq!(result.label, "words 25");
        assert!(result.personal_best.unwrap().is_new_best);
        assert!(h.bests.bests.borrow().get("words 25").is_some());
    }

    #[test]
    fn a_running_test_ignores_settings_and_the_bests_table() {
        let mut h = harness(Mode::Words);
        h.type_text("a");
        assert!(h.app.is_running());
        h.app.dispatch(Command::Change(SettingChange::Mode(1)));
        h.app.dispatch(Command::ToggleBests);
        assert_eq!(h.app.settings().mode, Mode::Words);
        assert_eq!(h.app.phase(), Phase::Test);
        assert!(h.settings.saved.borrow().is_empty());
    }

    #[test]
    fn changing_settings_saves_them_and_starts_a_new_test() {
        let mut h = harness(Mode::Words);
        h.app
            .dispatch(Command::Change(SettingChange::TogglePunctuation));
        assert!(h.app.settings().punctuation);
        assert_eq!(h.settings.saved.borrow().len(), 1);
        assert_eq!(h.created.get(), 2);
        assert_eq!(h.app.generation(), 1);
    }

    #[test]
    fn an_unchanged_setting_does_nothing_mid_test() {
        let mut h = harness(Mode::Zen);
        h.app.dispatch(Command::Change(SettingChange::Length(1)));
        assert_eq!(h.created.get(), 1);
        assert!(h.settings.saved.borrow().is_empty());
    }

    #[test]
    fn an_unchanged_setting_still_leaves_the_results_screen() {
        let mut h = harness(Mode::Quote);
        h.finish(2000.0);
        h.app
            .dispatch(Command::Change(SettingChange::TogglePunctuation));
        assert_eq!(h.app.phase(), Phase::Test);
    }

    #[test]
    fn the_bests_table_returns_to_the_results_it_covered() {
        let mut h = harness(Mode::Words);
        h.finish(2000.0);
        let result = h.app.result().cloned();
        h.app.dispatch(Command::ToggleBests);
        assert_eq!(h.app.phase(), Phase::Bests);
        assert_eq!(h.app.bests().unwrap().current, Some(0));
        h.app.dispatch(Command::ToggleBests);
        assert_eq!(h.app.result().cloned(), result);
    }

    #[test]
    fn the_bests_table_ignores_test_commands_and_settings() {
        let mut h = harness(Mode::Words);
        h.app.dispatch(Command::ToggleBests);
        for command in [
            Command::Type('a'),
            Command::Backspace,
            Command::DeleteWord,
            Command::End,
            Command::Repeat,
            Command::Change(SettingChange::Mode(1)),
        ] {
            h.app.dispatch(command);
            assert_eq!(h.app.phase(), Phase::Bests, "{command:?}");
        }
        assert_eq!(h.app.settings().mode, Mode::Words);
        assert!(!h.app.test().is_started());
    }

    #[test]
    fn move_only_affects_the_bests_table() {
        let mut h = harness(Mode::Words);
        h.app.dispatch(Command::Move(1));
        assert_eq!(h.app.screen(), &Screen::Test);
    }

    #[test]
    fn repeat_replays_only_from_the_results() {
        let mut h = harness(Mode::Words);
        h.app.dispatch(Command::Repeat);
        assert_eq!(h.repeated.get(), 0);
        h.finish(2000.0);
        h.app.dispatch(Command::Repeat);
        assert_eq!(h.repeated.get(), 1);
        assert_eq!(h.app.phase(), Phase::Test);
    }

    #[test]
    fn end_finishes_free_typing_and_restarts_anything_else() {
        let mut zen = harness(Mode::Zen);
        zen.type_text("hello ");
        zen.clock.advance(5000.0);
        zen.app.dispatch(Command::End);
        let result = zen.app.result().expect("zen ends on a result");
        assert!(result.personal_best.is_none(), "zen never counts");

        let mut words = harness(Mode::Words);
        words.type_text("a");
        words.app.dispatch(Command::End);
        assert_eq!(words.app.phase(), Phase::Test);
        assert_eq!(words.created.get(), 2);
    }

    #[test]
    fn tick_ends_an_expired_timed_test() {
        let mut h = harness(Mode::Time);
        h.type_text("a");
        h.clock.advance(31_000.0);
        h.app.tick();
        assert_eq!(h.app.phase(), Phase::Result);
        // Ticking elsewhere does nothing.
        h.app.tick();
        assert_eq!(h.app.phase(), Phase::Result);
    }

    #[test]
    fn quit_is_honoured_anywhere() {
        let mut h = harness(Mode::Words);
        h.app.dispatch(Command::Quit);
        assert!(h.app.should_quit());
        assert_eq!(h.app.prepared().settings.mode, Mode::Words);
    }
}
