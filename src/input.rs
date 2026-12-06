//! Maps key presses to commands.

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::app::{Command, Phase};
use crate::core::settings::SettingChange;

/// Maps a key press to a command, or `None` if the key does nothing.
///
/// Everywhere:
/// - `Ctrl-C` / `Ctrl-Q` quit, `Tab` starts a new test.
/// - `←` `→` change mode, `↑` `↓` change the duration, word count or quote
///   length, `Ctrl-P` toggles punctuation, `Ctrl-N` numbers and `Ctrl-L`
///   cycles the word list.
///
/// While testing:
/// - Any printable character, including space, is typed. Ctrl on its own
///   marks a shortcut, but Ctrl+Alt is AltGr on some layouts and still types.
/// - `Backspace` deletes a character; with Ctrl, Alt or Super it deletes a
///   word, as do `Ctrl-W` and `Ctrl-H` (what many terminals send for
///   Ctrl-Backspace).
/// - `Esc` ends a zen session, or otherwise starts a new test.
///
/// On the results screen: `Enter` for a new test, `r` to repeat it, and `q`
/// or `Esc` to quit.
pub fn command_for_key(key: KeyEvent, phase: Phase) -> Option<Command> {
    if key.kind == KeyEventKind::Release {
        return None;
    }
    let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
    let alt = key.modifiers.contains(KeyModifiers::ALT);
    let sup = key.modifiers.contains(KeyModifiers::SUPER);
    let shortcut = ctrl && !alt;

    let global = match key.code {
        KeyCode::Char('c' | 'q') if shortcut => Some(Command::Quit),
        KeyCode::Char('p') if shortcut => Some(Command::Change(SettingChange::TogglePunctuation)),
        KeyCode::Char('n') if shortcut => Some(Command::Change(SettingChange::ToggleNumbers)),
        KeyCode::Char('l') if shortcut => Some(Command::Change(SettingChange::Language)),
        KeyCode::Left => Some(Command::Change(SettingChange::Mode(-1))),
        KeyCode::Right => Some(Command::Change(SettingChange::Mode(1))),
        KeyCode::Up => Some(Command::Change(SettingChange::Length(1))),
        KeyCode::Down => Some(Command::Change(SettingChange::Length(-1))),
        KeyCode::Tab | KeyCode::BackTab => Some(Command::Restart),
        _ => None,
    };
    if global.is_some() {
        return global;
    }

    match phase {
        Phase::Result => match key.code {
            KeyCode::Enter => Some(Command::Restart),
            KeyCode::Char('r') if !ctrl && !sup => Some(Command::Repeat),
            KeyCode::Char('q') | KeyCode::Esc if !ctrl => Some(Command::Quit),
            _ => None,
        },
        Phase::Test => match key.code {
            KeyCode::Esc => Some(Command::End),
            KeyCode::Backspace if ctrl || alt || sup => Some(Command::DeleteWord),
            KeyCode::Backspace => Some(Command::Backspace),
            KeyCode::Char('w' | 'h') if shortcut => Some(Command::DeleteWord),
            KeyCode::Char(_) if sup || shortcut => None,
            KeyCode::Char(c) => Some(Command::Type(c)),
            _ => None,
        },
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
    fn maps_global_keys_in_both_phases() {
        for phase in [Phase::Test, Phase::Result] {
            let run = |k| command_for_key(k, phase);
            assert_eq!(run(key(KeyCode::Tab)), Some(Command::Restart));
            assert_eq!(
                run(with(KeyCode::Char('c'), KeyModifiers::CONTROL)),
                Some(Command::Quit)
            );
            assert_eq!(
                run(with(KeyCode::Char('q'), KeyModifiers::CONTROL)),
                Some(Command::Quit)
            );
            assert_eq!(
                run(key(KeyCode::Right)),
                Some(Command::Change(SettingChange::Mode(1)))
            );
            assert_eq!(
                run(key(KeyCode::Left)),
                Some(Command::Change(SettingChange::Mode(-1)))
            );
            assert_eq!(
                run(key(KeyCode::Up)),
                Some(Command::Change(SettingChange::Length(1)))
            );
            assert_eq!(
                run(key(KeyCode::Down)),
                Some(Command::Change(SettingChange::Length(-1)))
            );
            assert_eq!(
                run(with(KeyCode::Char('p'), KeyModifiers::CONTROL)),
                Some(Command::Change(SettingChange::TogglePunctuation))
            );
            assert_eq!(
                run(with(KeyCode::Char('n'), KeyModifiers::CONTROL)),
                Some(Command::Change(SettingChange::ToggleNumbers))
            );
            assert_eq!(
                run(with(KeyCode::Char('l'), KeyModifiers::CONTROL)),
                Some(Command::Change(SettingChange::Language))
            );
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
        assert_eq!(result(key(KeyCode::Char('q'))), Some(Command::Quit));
        assert_eq!(result(key(KeyCode::Char('x'))), None);
        assert_eq!(result(key(KeyCode::Backspace)), None);
    }

    #[test]
    fn ignores_key_releases() {
        let mut k = key(KeyCode::Char('a'));
        k.kind = KeyEventKind::Release;
        assert_eq!(test(k), None);
        k.kind = KeyEventKind::Repeat;
        assert_eq!(test(k), Some(Command::Type('a')));
    }
}
