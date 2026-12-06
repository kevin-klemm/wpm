//! Keys on the results screen.

use ratatui::crossterm::event::{KeyCode, KeyEvent};

use super::{Hint, HintContext, KeyMap, Modifiers, between_tests_command};
use crate::app::Command;

/// After a test: `Enter` for a new test, `r` to repeat it, `b` for personal
/// bests, `q` or `Esc` to quit, plus the keys shared between tests.
pub struct ResultKeys;

impl KeyMap for ResultKeys {
    fn command(&self, key: &KeyEvent) -> Option<Command> {
        if let Some(command) = between_tests_command(key) {
            return Some(command);
        }
        let m = Modifiers::of(key);
        if m.ctrl || m.sup {
            return None;
        }
        match key.code {
            KeyCode::Enter => Some(Command::Restart),
            KeyCode::Char('r') => Some(Command::Repeat),
            KeyCode::Char('b') => Some(Command::ToggleBests),
            KeyCode::Char('q') | KeyCode::Esc => Some(Command::Quit),
            _ => None,
        }
    }

    fn hints(&self, _: &HintContext) -> Vec<Hint> {
        vec![
            Hint::new("enter", "next test"),
            Hint::new("r", "repeat"),
            Hint::new("b", "bests"),
            Hint::new("←→↑↓", "settings"),
            Hint::new("q", "quit"),
        ]
    }
}
