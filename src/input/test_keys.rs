//! Keys on the test screen.

use ratatui::crossterm::event::{KeyCode, KeyEvent};

use super::{Hint, HintContext, KeyMap, Modifiers, between_tests_command};
use crate::app::Command;
use crate::core::settings::Mode;

/// While testing, printable characters are typed and editing keys edit.
///
/// - Any printable character, including space, is typed.
/// - `Backspace` deletes a character; with Ctrl, Alt or Super it deletes a
///   word, as do `Ctrl-W` and `Ctrl-H` (what many terminals send for
///   Ctrl-Backspace).
/// - `Esc` ends a zen session, or otherwise starts a new test.
/// - The settings keys, `Tab` and `Ctrl-B` work as between tests; the app
///   ignores the settings keys once a test is running.
pub struct TestKeys;

impl KeyMap for TestKeys {
    fn command(&self, key: &KeyEvent) -> Option<Command> {
        if let Some(command) = between_tests_command(key) {
            return Some(command);
        }
        let m = Modifiers::of(key);
        match key.code {
            KeyCode::Esc => Some(Command::End),
            KeyCode::Backspace if m.ctrl || m.alt || m.sup => Some(Command::DeleteWord),
            KeyCode::Backspace => Some(Command::Backspace),
            KeyCode::Char('w' | 'h') if m.shortcut => Some(Command::DeleteWord),
            KeyCode::Char(_) if m.sup || m.shortcut => None,
            KeyCode::Char(c) => Some(Command::Type(c)),
            _ => None,
        }
    }

    fn hints(&self, context: &HintContext) -> Vec<Hint> {
        let mut hints = Vec::new();
        if context.running {
            hints.push(Hint::new("tab", "restart"));
            if context.mode == Mode::Zen {
                hints.push(Hint::new("esc", "finish"));
            }
            return hints;
        }
        hints.push(Hint::new("←→", "mode"));
        if context.mode != Mode::Zen {
            hints.push(Hint::new("↑↓", "length"));
        }
        if context.mode.uses_generated_words() {
            hints.extend([
                Hint::new("^p", "punct"),
                Hint::new("^n", "nums"),
                Hint::new("^l", "list"),
            ]);
        }
        hints.extend([
            Hint::new("^b", "bests"),
            Hint::new("tab", "restart"),
            Hint::new("^c", "quit"),
        ]);
        hints
    }
}
