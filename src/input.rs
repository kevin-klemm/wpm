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
/// On the results screen: `Enter` for a new test, `r` to repeat it, `b` for
/// personal bests, and `q` or `Esc` to quit.
///
/// `Ctrl-B` opens the personal bests from the test screen too. There, `↑`
/// `↓` (or `k` `j`, `PgUp` `PgDn`, `Home` `End`) scroll, `Esc`, `b`, `q` or
/// `Enter` go back, and only `Tab` and the quit keys keep their usual
/// meaning.
pub fn command_for_key(key: KeyEvent, phase: Phase) -> Option<Command> {
    if key.kind == KeyEventKind::Release {
        return None;
    }
    let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
    let alt = key.modifiers.contains(KeyModifiers::ALT);
    let sup = key.modifiers.contains(KeyModifiers::SUPER);
    let shortcut = ctrl && !alt;

    if matches!(key.code, KeyCode::Char('c' | 'q')) && shortcut {
        return Some(Command::Quit);
    }
    if phase == Phase::Bests {
        return bests_command(key.code, shortcut);
    }

    let global = match key.code {
        KeyCode::Char('b') if shortcut => Some(Command::ToggleBests),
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
            KeyCode::Char('b') if !ctrl && !sup => Some(Command::ToggleBests),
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
        // Returned early above; kept so the match stays exhaustive.
        Phase::Bests => bests_command(key.code, shortcut),
    }
}

/// Rows a page key moves the personal bests selection.
pub const PAGE_ROWS: isize = 10;

/// Keys on the personal bests screen.
fn bests_command(code: KeyCode, shortcut: bool) -> Option<Command> {
    match code {
        KeyCode::Char('b') if shortcut => Some(Command::ToggleBests),
        _ if shortcut => None,
        KeyCode::Esc | KeyCode::Enter | KeyCode::Char('b' | 'q') => Some(Command::ToggleBests),
        KeyCode::Up | KeyCode::Char('k') => Some(Command::Move(-1)),
        KeyCode::Down | KeyCode::Char('j') => Some(Command::Move(1)),
        KeyCode::PageUp => Some(Command::Move(-PAGE_ROWS)),
        KeyCode::PageDown => Some(Command::Move(PAGE_ROWS)),
        KeyCode::Home => Some(Command::Move(isize::MIN)),
        KeyCode::End => Some(Command::Move(isize::MAX)),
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
    fn opens_personal_bests() {
        let ctrl_b = with(KeyCode::Char('b'), KeyModifiers::CONTROL);
        assert_eq!(test(ctrl_b), Some(Command::ToggleBests));
        assert_eq!(result(ctrl_b), Some(Command::ToggleBests));
        assert_eq!(result(key(KeyCode::Char('b'))), Some(Command::ToggleBests));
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
        assert_eq!(
            bests(with(KeyCode::Char('b'), KeyModifiers::CONTROL)),
            Some(Command::ToggleBests)
        );
        assert_eq!(bests(key(KeyCode::Up)), Some(Command::Move(-1)));
        assert_eq!(bests(key(KeyCode::Char('j'))), Some(Command::Move(1)));
        assert_eq!(
            bests(key(KeyCode::PageDown)),
            Some(Command::Move(PAGE_ROWS))
        );
        assert_eq!(bests(key(KeyCode::Home)), Some(Command::Move(isize::MIN)));
        assert_eq!(bests(key(KeyCode::Tab)), Some(Command::Restart));
        assert_eq!(
            bests(with(KeyCode::Char('c'), KeyModifiers::CONTROL)),
            Some(Command::Quit)
        );
        // Settings keys do nothing here.
        assert_eq!(bests(key(KeyCode::Left)), None);
        assert_eq!(bests(with(KeyCode::Char('p'), KeyModifiers::CONTROL)), None);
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
}
