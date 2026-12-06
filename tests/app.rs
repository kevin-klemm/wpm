//! End-to-end tests of a session: commands in, screens and saved data out,
//! with a manual clock, an in-memory store and fixed content.

use std::rc::Rc;

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use wpm::app::{App, Command, Phase, Services};
use wpm::core::bests::MIN_RECORDED_MS;
use wpm::core::clock::FixedWallClock;
use wpm::core::clock::ManualClock;
use wpm::core::factory::{ContentProvider, TestFactory};
use wpm::core::random::Mulberry32;
use wpm::core::settings::{Language, Mode, SettingChange, TestSettings};
use wpm::core::text::quotes::Quote;
use wpm::input::command_for_key;
use wpm::storage::json_bests::JsonBestsRepository;
use wpm::storage::json_settings::JsonSettingsStore;
use wpm::storage::store::{KeyValueStore, MemoryStore};
use wpm::ui::Ui;

struct Content {
    quotes: Vec<Quote>,
}

impl ContentProvider for Content {
    fn words(&self, _: Language) -> Rc<[String]> {
        ["alpha", "beta", "gamma", "delta"]
            .iter()
            .map(|w| (*w).to_owned())
            .collect()
    }

    fn quotes(&self) -> &[Quote] {
        &self.quotes
    }
}

struct Session {
    app: App,
    clock: ManualClock,
    store: Rc<MemoryStore>,
}

impl Session {
    fn new(settings: TestSettings) -> Self {
        let clock = ManualClock::new();
        let store = Rc::new(MemoryStore::new());
        let factory = TestFactory::new(
            Box::new(Content {
                quotes: vec![Quote {
                    text: "hello there".into(),
                    source: "a friend".into(),
                }],
            }),
            Box::new(Mulberry32::new(1)),
            Rc::new(clock.clone()),
        );
        let kv: Rc<dyn KeyValueStore> = store.clone();
        let services = Services {
            tests: Box::new(factory),
            settings: Box::new(JsonSettingsStore::new(Rc::clone(&kv))),
            bests: Box::new(JsonBestsRepository::new(kv)),
            // Every best is dated 1970-01-01, so screens are stable.
            wall_clock: Box::new(FixedWallClock(0.0)),
        };
        let app = App::new(services, settings);
        Self { app, clock, store }
    }

    fn words(count: u32) -> Self {
        Self::new(TestSettings {
            mode: Mode::Words,
            word_count: count,
            ..TestSettings::default()
        })
    }

    fn type_text(&mut self, text: &str) {
        for c in text.chars() {
            self.app.dispatch(Command::Type(c));
        }
    }

    /// Types every remaining target word correctly, `ms` apart.
    fn type_all(&mut self, ms: f64) {
        while self.app.phase() == Phase::Test {
            let test = self.app.test();
            let word = test.words()[test.index()].target_string();
            self.clock.advance(ms);
            self.type_text(&format!("{word} "));
        }
    }

    fn key(&mut self, code: KeyCode, modifiers: KeyModifiers) {
        if let Some(cmd) = command_for_key(KeyEvent::new(code, modifiers), self.app.phase()) {
            self.app.dispatch(cmd);
        }
    }

    fn screen(&self, ui: &mut Ui) -> String {
        let mut terminal = Terminal::new(TestBackend::new(90, 24)).unwrap();
        terminal.draw(|f| ui.draw(f, &self.app)).unwrap();
        let buf = terminal.backend().buffer();
        (0..buf.area.height)
            .map(|y| {
                (0..buf.area.width)
                    .map(|x| buf[(x, y)].symbol().to_owned())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

#[test]
fn a_words_test_runs_to_a_result_and_sets_a_personal_best() {
    let mut s = Session::words(10);
    assert_eq!(s.app.phase(), Phase::Test);
    s.type_all(500.0);

    assert_eq!(s.app.phase(), Phase::Result);
    let result = s.app.result().unwrap();
    assert_eq!(result.label, "words 10");
    assert_eq!(result.stats.accuracy, 100.0);
    assert!(result.stats.wpm > 0.0);
    let best = result.personal_best.unwrap();
    assert!(best.is_new_best && best.previous.is_none());
    assert!(s.store.get("personal-bests").unwrap().contains("words 10"));
}

#[test]
fn a_second_slower_run_reports_the_best_to_beat() {
    let mut s = Session::words(10);
    s.type_all(300.0);
    s.app.dispatch(Command::Restart);
    s.type_all(900.0);
    let best = s.app.result().unwrap().personal_best.unwrap();
    assert!(!best.is_new_best);
    assert!(best.previous.is_some());
}

#[test]
fn a_very_short_test_is_not_recorded() {
    let mut s = Session::words(1);
    s.type_all(MIN_RECORDED_MS / 10.0);
    assert_eq!(s.app.phase(), Phase::Result);
    assert!(s.app.result().unwrap().personal_best.is_none());
    assert!(s.store.get("personal-bests").is_none());
}

#[test]
fn a_timed_test_ends_on_a_tick() {
    let mut s = Session::new(TestSettings {
        seconds: 15,
        ..TestSettings::default()
    });
    s.type_text("al");
    s.clock.advance(15_001.0);
    assert_eq!(s.app.phase(), Phase::Test);
    s.app.tick();
    assert_eq!(s.app.phase(), Phase::Result);
    assert_eq!(s.app.result().unwrap().stats.duration_ms, 15_000.0);
}

#[test]
fn repeat_replays_the_same_words() {
    let mut s = Session::words(5);
    let before = s.app.test().targets();
    s.type_all(500.0);
    s.app.dispatch(Command::Repeat);
    assert_eq!(s.app.phase(), Phase::Test);
    assert_eq!(s.app.test().targets(), before);
    assert!(!s.app.test().is_started());
}

#[test]
fn repeat_is_ignored_mid_test() {
    let mut s = Session::words(5);
    let generation = s.app.generation();
    s.app.dispatch(Command::Repeat);
    assert_eq!(s.app.generation(), generation);
}

#[test]
fn restart_starts_fresh_text_and_bumps_the_generation() {
    let mut s = Session::words(25);
    s.type_text("x");
    let generation = s.app.generation();
    s.app.dispatch(Command::Restart);
    assert!(!s.app.test().is_started());
    assert_eq!(s.app.generation(), generation + 1);
}

#[test]
fn settings_change_between_tests_and_are_saved() {
    let mut s = Session::new(TestSettings::default());
    s.key(KeyCode::Right, KeyModifiers::NONE);
    assert_eq!(s.app.settings().mode, Mode::Words);
    s.key(KeyCode::Char('p'), KeyModifiers::CONTROL);
    assert!(s.app.settings().punctuation);
    assert_eq!(s.app.prepared().settings, *s.app.settings());

    let saved = s.store.get("settings").unwrap();
    assert!(saved.contains("\"mode\": \"words\""), "{saved}");
    assert!(saved.contains("\"punctuation\": true"), "{saved}");
}

#[test]
fn settings_cannot_change_while_a_test_runs() {
    let mut s = Session::new(TestSettings::default());
    s.type_text("a");
    s.app.dispatch(Command::Change(SettingChange::Mode(1)));
    assert_eq!(s.app.settings().mode, Mode::Time);
    assert!(s.app.test().is_started());
}

#[test]
fn settings_can_change_from_the_results_screen() {
    let mut s = Session::words(3);
    s.type_all(500.0);
    s.app.dispatch(Command::Change(SettingChange::Length(1)));
    assert_eq!(s.app.phase(), Phase::Test);
    assert_eq!(s.app.settings().word_count, 10);
}

#[test]
fn escape_finishes_zen_but_restarts_other_modes() {
    let mut zen = Session::new(TestSettings {
        mode: Mode::Zen,
        ..TestSettings::default()
    });
    zen.type_text("free typing ");
    zen.clock.advance(5_000.0);
    zen.key(KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(zen.app.phase(), Phase::Result);
    // Zen sessions never count towards personal bests.
    assert!(zen.app.result().unwrap().personal_best.is_none());

    let mut words = Session::words(10);
    words.type_text("alp");
    let generation = words.app.generation();
    words.key(KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(words.app.phase(), Phase::Test);
    assert_eq!(words.app.generation(), generation + 1);
    assert!(!words.app.test().is_started());
}

#[test]
fn escape_on_an_idle_zen_session_starts_over() {
    let mut s = Session::new(TestSettings {
        mode: Mode::Zen,
        ..TestSettings::default()
    });
    s.key(KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(s.app.phase(), Phase::Test);
}

#[test]
fn quits_from_either_screen() {
    let mut s = Session::words(3);
    s.key(KeyCode::Char('c'), KeyModifiers::CONTROL);
    assert!(s.app.should_quit());

    let mut r = Session::words(3);
    r.type_all(500.0);
    r.key(KeyCode::Char('q'), KeyModifiers::NONE);
    assert!(r.app.should_quit());
}

#[test]
fn typing_is_ignored_on_the_results_screen() {
    let mut s = Session::words(3);
    s.type_all(500.0);
    let stats = s.app.result().unwrap().stats.clone();
    s.app.dispatch(Command::Type('x'));
    s.app.dispatch(Command::Backspace);
    s.app.dispatch(Command::DeleteWord);
    s.app.dispatch(Command::End);
    assert_eq!(s.app.phase(), Phase::Result);
    assert_eq!(s.app.result().unwrap().stats, stats);
}

#[test]
fn quote_results_show_their_source() {
    let mut s = Session::new(TestSettings {
        mode: Mode::Quote,
        ..TestSettings::default()
    });
    assert_eq!(s.app.test().targets(), ["hello", "there"]);
    s.clock.advance(1000.0);
    s.type_text("hello ");
    s.clock.advance(1000.0);
    s.type_text("there");
    assert_eq!(s.app.phase(), Phase::Result);

    let mut ui = Ui::new();
    let screen = s.screen(&mut ui);
    assert!(screen.contains("— a friend"), "{screen}");
    // The only quote is short, so a medium request falls back to it.
    assert!(screen.contains("test quote medium"), "{screen}");
}

#[test]
fn the_test_screen_shows_settings_text_and_hints() {
    let s = Session::words(10);
    let mut ui = Ui::new();
    let screen = s.screen(&mut ui);
    assert!(screen.contains("punctuation numbers │ time words quote zen │ 10 25 50 100"));
    assert!(screen.contains("0/10"));
    let first = &s.app.test().words()[0].target_string();
    assert!(screen.contains(first.as_str()));
    assert!(screen.contains("tab restart"));
}

#[test]
fn controls_fade_while_typing() {
    let mut s = Session::words(10);
    s.type_text("a");
    let mut ui = Ui::new();
    let screen = s.screen(&mut ui);
    assert!(!screen.contains("punctuation"), "{screen}");
    assert!(screen.contains("tab restart"));
    assert!(screen.contains("0/10"));
}

#[test]
fn the_results_screen_shows_the_numbers() {
    let mut s = Session::words(10);
    s.type_all(400.0);
    let mut ui = Ui::new();
    let screen = s.screen(&mut ui);
    assert!(screen.contains("wpm"), "{screen}");
    assert!(screen.contains("100% acc"));
    assert!(screen.contains("test words 10"));
    assert!(screen.contains("★ new personal best"));
    assert!(screen.contains("enter next test"));
}

#[test]
fn a_tiny_terminal_gets_a_message() {
    let s = Session::words(10);
    let mut ui = Ui::new();
    let mut terminal = Terminal::new(TestBackend::new(20, 5)).unwrap();
    terminal.draw(|f| ui.draw(f, &s.app)).unwrap();
    let text: String = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|c| c.symbol())
        .collect();
    assert!(text.contains("terminal"));
}

#[test]
fn personal_bests_open_from_an_idle_test_and_go_back_to_it() {
    let mut s = Session::words(10);
    let generation = s.app.generation();
    s.key(KeyCode::Char('b'), KeyModifiers::CONTROL);
    assert_eq!(s.app.phase(), Phase::Bests);
    assert!(s.app.bests().unwrap().entries.is_empty());

    let mut ui = Ui::new();
    let screen = s.screen(&mut ui);
    assert!(screen.contains("personal bests"), "{screen}");
    assert!(screen.contains("No personal bests yet"));
    assert!(screen.contains("esc back"));

    s.key(KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(s.app.phase(), Phase::Test);
    assert_eq!(
        s.app.generation(),
        generation,
        "the same test is still there"
    );
    assert!(s.app.bests().is_none());
}

#[test]
fn personal_bests_open_from_the_results_and_go_back_to_them() {
    let mut s = Session::words(10);
    s.type_all(400.0);
    let wpm = s.app.result().unwrap().stats.wpm;
    s.key(KeyCode::Char('b'), KeyModifiers::NONE);
    assert_eq!(s.app.phase(), Phase::Bests);

    let bests = s.app.bests().unwrap();
    assert_eq!(bests.entries.len(), 1);
    assert_eq!(bests.entries[0].0, "words 10");
    assert_eq!(bests.entries[0].1.wpm, wpm);
    assert_eq!(bests.current, Some(0));

    let mut ui = Ui::new();
    let screen = s.screen(&mut ui);
    assert!(screen.contains("words 10"), "{screen}");
    assert!(screen.contains("100%"));

    s.key(KeyCode::Char('q'), KeyModifiers::NONE);
    assert_eq!(s.app.phase(), Phase::Result);
    assert!(!s.app.should_quit(), "q closes the table, not the app");
    assert_eq!(s.app.result().unwrap().stats.wpm, wpm);
}

#[test]
fn personal_bests_cannot_open_mid_test() {
    let mut s = Session::words(10);
    s.type_text("a");
    s.app.dispatch(Command::ToggleBests);
    assert_eq!(s.app.phase(), Phase::Test);
    assert!(s.app.bests().is_none());
}

#[test]
fn personal_bests_select_the_current_configuration_and_scroll() {
    let mut s = Session::words(10);
    s.type_all(400.0);
    for count in [25, 50] {
        s.app.dispatch(Command::Change(SettingChange::Length(1)));
        assert_eq!(s.app.settings().word_count, count);
        s.type_all(400.0);
    }
    s.app.dispatch(Command::ToggleBests);
    let bests = s.app.bests().unwrap();
    let labels: Vec<&str> = bests.entries.iter().map(|(l, _)| l.as_str()).collect();
    assert_eq!(labels, ["words 10", "words 25", "words 50"]);
    assert_eq!(bests.current, Some(2));
    assert_eq!(bests.selected, 2);

    let selected = |s: &Session| s.app.bests().unwrap().selected;
    s.key(KeyCode::Down, KeyModifiers::NONE);
    assert_eq!(selected(&s), 2, "stops at the end");
    s.key(KeyCode::Home, KeyModifiers::NONE);
    assert_eq!(selected(&s), 0);
    s.key(KeyCode::Up, KeyModifiers::NONE);
    assert_eq!(selected(&s), 0, "stops at the start");
    s.key(KeyCode::Char('j'), KeyModifiers::NONE);
    assert_eq!(selected(&s), 1);
}

#[test]
fn settings_do_not_change_from_the_personal_bests() {
    let mut s = Session::words(10);
    s.app.dispatch(Command::ToggleBests);
    s.app.dispatch(Command::Change(SettingChange::Mode(1)));
    assert_eq!(s.app.settings().mode, Mode::Words);
    assert_eq!(s.app.phase(), Phase::Bests);
}

#[test]
fn tab_from_the_personal_bests_starts_a_new_test() {
    let mut s = Session::words(10);
    s.type_all(400.0);
    s.app.dispatch(Command::ToggleBests);
    s.key(KeyCode::Tab, KeyModifiers::NONE);
    assert_eq!(s.app.phase(), Phase::Test);
    assert!(s.app.bests().is_none());
    assert!(!s.app.test().is_started());
}
