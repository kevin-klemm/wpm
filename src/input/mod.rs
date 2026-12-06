//! Keyboard input: which key does what on each screen, and the hints that
//! describe it.
//!
//! Each screen has a [`KeyMap`] that owns both its bindings and its hints,
//! so the footer can never drift from what the keys actually do. Adding a
//! screen means adding a key map, not editing the others.

mod bests_keys;
mod result_keys;
mod test_keys;

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::app::{App, Command, Phase};
use crate::core::settings::{Mode, SettingChange};
pub use bests_keys::{BestsKeys, PAGE_ROWS};
pub use result_keys::ResultKeys;
pub use test_keys::TestKeys;

/// One entry in the footer: a key and what it does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hint {
    pub key: &'static str,
    pub action: &'static str,
}

impl Hint {
    pub const fn new(key: &'static str, action: &'static str) -> Self {
        Self { key, action }
    }
}

/// What the hints depend on besides the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HintContext {
    pub mode: Mode,
    /// Whether a test is under way.
    pub running: bool,
}

impl HintContext {
    pub fn of(app: &App) -> Self {
        Self {
            mode: app.settings().mode,
            running: app.is_running(),
        }
    }
}

/// The keys of one screen.
pub trait KeyMap {
    /// The command for `key`, or `None` if it does nothing here.
    fn command(&self, key: &KeyEvent) -> Option<Command>;
    /// The keys worth showing right now, most useful first.
    fn hints(&self, context: &HintContext) -> Vec<Hint>;
}

/// The key map for a screen.
pub fn keymap(phase: Phase) -> &'static dyn KeyMap {
    match phase {
        Phase::Test => &TestKeys,
        Phase::Result => &ResultKeys,
        Phase::Bests => &BestsKeys,
    }
}

/// Maps a key press to a command on the given screen. `Ctrl-C` and `Ctrl-Q`
/// quit everywhere; key releases are ignored.
pub fn command_for_key(key: KeyEvent, phase: Phase) -> Option<Command> {
    if key.kind == KeyEventKind::Release {
        return None;
    }
    if Modifiers::of(&key).shortcut && matches!(key.code, KeyCode::Char('c' | 'q')) {
        return Some(Command::Quit);
    }
    keymap(phase).command(&key)
}

/// The modifier state of a key press, decoded once.
#[derive(Debug, Clone, Copy)]
struct Modifiers {
    ctrl: bool,
    alt: bool,
    sup: bool,
    /// Ctrl without Alt: a shortcut. Ctrl+Alt is AltGr on some layouts and
    /// types a character instead.
    shortcut: bool,
}

impl Modifiers {
    fn of(key: &KeyEvent) -> Self {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        Self {
            ctrl,
            alt,
            sup: key.modifiers.contains(KeyModifiers::SUPER),
            shortcut: ctrl && !alt,
        }
    }
}

/// The keys shared by the test and results screens: settings, a new test
/// and the personal bests table.
fn between_tests_command(key: &KeyEvent) -> Option<Command> {
    let shortcut = Modifiers::of(key).shortcut;
    let change = |c| Some(Command::Change(c));
    match key.code {
        KeyCode::Char('b') if shortcut => Some(Command::ToggleBests),
        KeyCode::Char('p') if shortcut => change(SettingChange::TogglePunctuation),
        KeyCode::Char('n') if shortcut => change(SettingChange::ToggleNumbers),
        KeyCode::Char('l') if shortcut => change(SettingChange::Language),
        KeyCode::Left => change(SettingChange::Mode(-1)),
        KeyCode::Right => change(SettingChange::Mode(1)),
        KeyCode::Up => change(SettingChange::Length(1)),
        KeyCode::Down => change(SettingChange::Length(-1)),
        KeyCode::Tab | KeyCode::BackTab => Some(Command::Restart),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn with(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
        KeyEvent::new(code, modifiers)
    }

    fn test(k: KeyEvent) -> Option<Command> {
        command_for_key(k, Phase::Test)
    }

    fn result(k: KeyEvent) -> Option<Command> {
        command_for_key(k, Phase::Result)
    }

    fn context(mode: Mode, running: bool) -> HintContext {
        HintContext { mode, running }
    }

    fn keys(phase: Phase, context: HintContext) -> Vec<&'static str> {
        keymap(phase)
            .hints(&context)
            .iter()
            .map(|h| h.key)
            .collect()
    }

    #[test]
    fn types_printable_characters() {
        assert_eq!(test(key(KeyCode::Char('a'))), Some(Command::Type('a')));
        assert_eq!(test(key(KeyCode::Char(' '))), Some(Command::Type(' ')));
        assert_eq!(
            test(with(KeyCode::Char('A'), KeyModifiers::SHIFT)),
            Some(Command::Type('A'))
        );
        // AltGr arrives as Ctrl+Alt.
        let altgr = KeyModifiers::CONTROL | KeyModifiers::ALT;
        assert_eq!(
            test(with(KeyCode::Char('@'), altgr)),
            Some(Command::Type('@'))
        );
    }

    #[test]
    fn leaves_other_shortcuts_alone() {
        assert_eq!(test(with(KeyCode::Char('x'), KeyModifiers::CONTROL)), None);
        assert_eq!(test(with(KeyCode::Char('a'), KeyModifiers::SUPER)), None);
        assert_eq!(test(key(KeyCode::F(5))), None);
        assert_eq!(test(key(KeyCode::Enter)), None);
    }

    #[test]
    fn deletes_characters_and_words() {
        assert_eq!(test(key(KeyCode::Backspace)), Some(Command::Backspace));
        for m in [
            KeyModifiers::CONTROL,
            KeyModifiers::ALT,
            KeyModifiers::SUPER,
        ] {
            assert_eq!(test(with(KeyCode::Backspace, m)), Some(Command::DeleteWord));
        }
        for c in ['w', 'h'] {
            assert_eq!(
                test(with(KeyCode::Char(c), KeyModifiers::CONTROL)),
                Some(Command::DeleteWord)
            );
        }
    }

    #[test]
    fn maps_keys_shared_between_tests() {
        for phase in [Phase::Test, Phase::Result] {
            let run = |k| command_for_key(k, phase);
            let ctrl = |c| with(KeyCode::Char(c), KeyModifiers::CONTROL);
            let change = |c| Some(Command::Change(c));
            assert_eq!(run(key(KeyCode::Tab)), Some(Command::Restart));
            assert_eq!(run(key(KeyCode::BackTab)), Some(Command::Restart));
            assert_eq!(run(ctrl('c')), Some(Command::Quit));
            assert_eq!(run(ctrl('q')), Some(Command::Quit));
            assert_eq!(run(ctrl('b')), Some(Command::ToggleBests));
            assert_eq!(run(key(KeyCode::Right)), change(SettingChange::Mode(1)));
            assert_eq!(run(key(KeyCode::Left)), change(SettingChange::Mode(-1)));
            assert_eq!(run(key(KeyCode::Up)), change(SettingChange::Length(1)));
            assert_eq!(run(key(KeyCode::Down)), change(SettingChange::Length(-1)));
            assert_eq!(run(ctrl('p')), change(SettingChange::TogglePunctuation));
            assert_eq!(run(ctrl('n')), change(SettingChange::ToggleNumbers));
            assert_eq!(run(ctrl('l')), change(SettingChange::Language));
        }
    }

    #[test]
    fn escape_ends_a_test_but_quits_from_results() {
        assert_eq!(test(key(KeyCode::Esc)), Some(Command::End));
        assert_eq!(result(key(KeyCode::Esc)), Some(Command::Quit));
    }

    #[test]
    fn maps_results_screen_keys() {
        assert_eq!(result(key(KeyCode::Enter)), Some(Command::Restart));
        assert_eq!(result(key(KeyCode::Char('r'))), Some(Command::Repeat));
        assert_eq!(result(key(KeyCode::Char('b'))), Some(Command::ToggleBests));
        assert_eq!(result(key(KeyCode::Char('q'))), Some(Command::Quit));
        assert_eq!(result(key(KeyCode::Char('x'))), None);
        assert_eq!(result(key(KeyCode::Backspace)), None);
        assert_eq!(
            result(with(KeyCode::Char('r'), KeyModifiers::CONTROL)),
            None
        );
        assert_eq!(result(with(KeyCode::Enter, KeyModifiers::SUPER)), None);
        // A plain `b` is typed during a test.
        assert_eq!(test(key(KeyCode::Char('b'))), Some(Command::Type('b')));
    }

    #[test]
    fn maps_personal_bests_keys() {
        let bests = |k| command_for_key(k, Phase::Bests);
        for code in [
            KeyCode::Esc,
            KeyCode::Enter,
            KeyCode::Char('b'),
            KeyCode::Char('q'),
        ] {
            assert_eq!(bests(key(code)), Some(Command::ToggleBests));
        }
        let ctrl = |c| with(KeyCode::Char(c), KeyModifiers::CONTROL);
        assert_eq!(bests(ctrl('b')), Some(Command::ToggleBests));
        assert_eq!(bests(key(KeyCode::Up)), Some(Command::Move(-1)));
        assert_eq!(bests(key(KeyCode::Char('k'))), Some(Command::Move(-1)));
        assert_eq!(bests(key(KeyCode::Down)), Some(Command::Move(1)));
        assert_eq!(bests(key(KeyCode::Char('j'))), Some(Command::Move(1)));
        assert_eq!(bests(key(KeyCode::PageUp)), Some(Command::Move(-PAGE_ROWS)));
        assert_eq!(
            bests(key(KeyCode::PageDown)),
            Some(Command::Move(PAGE_ROWS))
        );
        assert_eq!(bests(key(KeyCode::Home)), Some(Command::Move(isize::MIN)));
        assert_eq!(bests(key(KeyCode::End)), Some(Command::Move(isize::MAX)));
        assert_eq!(bests(key(KeyCode::Tab)), Some(Command::Restart));
        assert_eq!(bests(ctrl('c')), Some(Command::Quit));
        // Settings keys do nothing here.
        assert_eq!(bests(key(KeyCode::Left)), None);
        assert_eq!(bests(ctrl('p')), None);
        assert_eq!(bests(key(KeyCode::Char('x'))), None);
    }

    #[test]
    fn ignores_key_releases() {
        let mut k = key(KeyCode::Char('a'));
        k.kind = KeyEventKind::Release;
        assert_eq!(test(k), None);
        k.kind = KeyEventKind::Repeat;
        assert_eq!(test(k), Some(Command::Type('a')));
    }

    #[test]
    fn idle_test_hints_show_only_relevant_settings() {
        assert_eq!(
            keys(Phase::Test, context(Mode::Time, false)),
            ["←→", "↑↓", "^p", "^n", "^l", "^b", "tab", "^c"]
        );
        assert_eq!(
            keys(Phase::Test, context(Mode::Quote, false)),
            ["←→", "↑↓", "^b", "tab", "^c"]
        );
        assert_eq!(
            keys(Phase::Test, context(Mode::Zen, false)),
            ["←→", "^b", "tab", "^c"]
        );
    }

    #[test]
    fn running_test_hints_are_minimal() {
        assert_eq!(keys(Phase::Test, context(Mode::Time, true)), ["tab"]);
        assert_eq!(keys(Phase::Test, context(Mode::Zen, true)), ["tab", "esc"]);
    }

    #[test]
    fn result_and_bests_hints() {
        let ctx = context(Mode::Time, false);
        assert_eq!(keys(Phase::Result, ctx), ["enter", "r", "b", "←→↑↓", "q"]);
        assert_eq!(keys(Phase::Bests, ctx), ["↑↓", "esc", "tab", "^c"]);
    }

    /// Every hinted key must do something on its screen, so the footer
    /// cannot advertise a dead key.
    #[test]
    fn every_hint_names_a_bound_key() {
        let bound = |phase: Phase, k: &str| -> bool {
            let codes: Vec<KeyEvent> = match k {
                "←→" => vec![key(KeyCode::Left), key(KeyCode::Right)],
                "↑↓" => vec![key(KeyCode::Up), key(KeyCode::Down)],
                "←→↑↓" => vec![key(KeyCode::Left), key(KeyCode::Up)],
                "tab" => vec![key(KeyCode::Tab)],
                "esc" => vec![key(KeyCode::Esc)],
                "enter" => vec![key(KeyCode::Enter)],
                ctrl if ctrl.starts_with('^') => {
                    let c = ctrl.chars().nth(1).unwrap();
                    vec![with(KeyCode::Char(c), KeyModifiers::CONTROL)]
                }
                plain => vec![key(KeyCode::Char(plain.chars().next().unwrap()))],
            };
            codes
                .into_iter()
                .all(|k| command_for_key(k, phase).is_some())
        };
        for phase in [Phase::Test, Phase::Result, Phase::Bests] {
            for mode in Mode::ALL {
                for running in [false, true] {
                    for hint in keymap(phase).hints(&context(*mode, running)) {
                        assert!(bound(phase, hint.key), "{phase:?}: {hint:?}");
                    }
                }
            }
        }
    }
}
