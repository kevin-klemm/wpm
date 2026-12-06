//! The session controller: turns commands into test state and records the
//! result when a test ends. It performs no terminal I/O, so the whole flow
//! can be driven from tests with a manual clock.

use crate::core::factory::{PreparedTest, TestFactory};
use crate::core::settings::{SettingChange, TestSettings};
use crate::core::text::quotes::Quote;
use crate::core::typing_test::{TestStats, TypingTest};
use crate::storage::personal_bests::{
    Candidate, PersonalBest, PersonalBestOutcome, PersonalBestStore,
};
use crate::storage::settings_repository::SettingsRepository;

/// Tests shorter than this are too short for their speed to mean anything.
pub const MIN_RECORDED_MS: f64 = 1000.0;

/// Which screen is showing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Test,
    Result,
    /// The personal bests table.
    Bests,
}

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
    /// Changes the settings and starts a new test. Ignored while a test is
    /// running, so a stray arrow key cannot throw a test away.
    Change(SettingChange),
    /// Opens the personal bests table, or closes it and goes back to where
    /// it was opened from. Ignored while a test is running.
    ToggleBests,
    /// Moves the selection in the personal bests table.
    Move(isize),
    Quit,
}

/// Everything the results screen shows.
#[derive(Debug, Clone)]
pub struct ResultModel {
    pub label: String,
    pub stats: TestStats,
    pub quote: Option<Quote>,
    /// How the result compared with the personal best, or `None` if the
    /// result was not eligible.
    pub personal_best: Option<PersonalBestOutcome>,
}

/// Everything the personal bests screen shows: a snapshot of the bests
/// taken when it opened.
#[derive(Debug, Clone, PartialEq)]
pub struct BestsModel {
    /// Every best, ordered by label.
    pub entries: Vec<(String, PersonalBest)>,
    /// The row for the current configuration, if it has a best.
    pub current: Option<usize>,
    /// The highlighted row; the table scrolls to keep it in view.
    pub selected: usize,
}

impl BestsModel {
    fn new(entries: Vec<(String, PersonalBest)>, label: &str) -> Self {
        let current = entries.iter().position(|(l, _)| l == label);
        Self {
            entries,
            current,
            selected: current.unwrap_or(0),
        }
    }

    /// Moves the selection by `step` rows, stopping at either end.
    fn move_by(&mut self, step: isize) {
        let last = self.entries.len().saturating_sub(1);
        self.selected = self.selected.saturating_add_signed(step).min(last);
    }
}

/// One session of typing tests.
pub struct App {
    factory: TestFactory,
    settings_repo: SettingsRepository,
    bests: PersonalBestStore,
    settings: TestSettings,
    current: PreparedTest,
    phase: Phase,
    result: Option<ResultModel>,
    bests_view: Option<BestsModel>,
    /// The screen to go back to when the bests table closes.
    bests_return: Phase,
    generation: u64,
    quit: bool,
}

impl App {
    pub fn new(
        mut factory: TestFactory,
        settings_repo: SettingsRepository,
        bests: PersonalBestStore,
        settings: TestSettings,
    ) -> Self {
        let current = factory.create(settings);
        Self {
            factory,
            settings_repo,
            bests,
            settings,
            current,
            phase: Phase::Test,
            result: None,
            bests_view: None,
            bests_return: Phase::Test,
            generation: 0,
            quit: false,
        }
    }

    pub fn phase(&self) -> Phase {
        self.phase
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
        self.result.as_ref()
    }

    /// The personal bests table, while it is showing.
    pub fn bests(&self) -> Option<&BestsModel> {
        self.bests_view.as_ref()
    }

    /// Changes whenever a new test starts, so views can reset their state.
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// Whether a test is under way and the clock is running.
    pub fn is_running(&self) -> bool {
        self.phase == Phase::Test && self.current.test.is_started()
    }

    pub fn should_quit(&self) -> bool {
        self.quit
    }

    pub fn dispatch(&mut self, command: Command) {
        match command {
            Command::Quit => self.quit = true,
            Command::Restart => self.new_test(),
            Command::Repeat => {
                if self.phase == Phase::Result {
                    self.repeat_test();
                }
            }
            Command::Change(change) => {
                if !self.is_running() && self.phase != Phase::Bests {
                    self.change_settings(self.settings.apply(change));
                }
            }
            Command::ToggleBests => self.toggle_bests(),
            Command::Move(step) => {
                if let Some(view) = self.bests_view.as_mut() {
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
        if self.phase != Phase::Test {
            return;
        }
        self.current.test.tick();
        if self.current.test.is_finished() {
            self.show_result();
        }
    }

    fn edit(&mut self, f: impl FnOnce(&mut TypingTest)) {
        if self.phase != Phase::Test {
            return;
        }
        f(&mut self.current.test);
        self.after_input();
    }

    fn end(&mut self) {
        if self.phase != Phase::Test {
            return;
        }
        let test = &mut self.current.test;
        if !test.is_freeform() || !test.is_started() {
            self.new_test();
            return;
        }
        test.finish();
        self.after_input();
    }

    fn toggle_bests(&mut self) {
        match self.phase {
            Phase::Bests => {
                self.phase = self.bests_return;
                self.bests_view = None;
            }
            _ if self.is_running() => {}
            phase => {
                let entries = self.bests.all().into_iter().collect();
                self.bests_view = Some(BestsModel::new(entries, &self.settings.label()));
                self.bests_return = phase;
                self.phase = Phase::Bests;
            }
        }
    }

    fn change_settings(&mut self, settings: TestSettings) {
        if settings == self.settings && self.phase == Phase::Test {
            return;
        }
        self.settings = settings;
        self.settings_repo.save(&settings);
        self.new_test();
    }

    fn new_test(&mut self) {
        let prepared = self.factory.create(self.settings);
        self.show_test(prepared);
    }

    fn repeat_test(&mut self) {
        let prepared = self.factory.repeat(&self.current);
        self.show_test(prepared);
    }

    fn show_test(&mut self, prepared: PreparedTest) {
        self.current = prepared;
        self.phase = Phase::Test;
        self.result = None;
        self.bests_view = None;
        self.generation += 1;
    }

    fn after_input(&mut self) {
        if self.current.test.is_finished() {
            self.show_result();
        }
    }

    fn show_result(&mut self) {
        let stats = self.current.test.stats();
        let label = self.current.settings.label();
        let personal_best = self.record_best(&label, &stats);
        self.result = Some(ResultModel {
            label,
            stats,
            quote: self.current.quote.clone(),
            personal_best,
        });
        self.phase = Phase::Result;
    }

    /// Offers the result as a personal best, if it is the kind that counts.
    fn record_best(&self, label: &str, stats: &TestStats) -> Option<PersonalBestOutcome> {
        if self.current.test.is_freeform() || stats.duration_ms < MIN_RECORDED_MS {
            return None;
        }
        Some(self.bests.submit(
            label,
            Candidate {
                wpm: stats.wpm,
                raw_wpm: stats.raw_wpm,
                accuracy: stats.accuracy,
            },
        ))
    }
}
