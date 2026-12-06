//! Keys on the personal bests screen.

use ratatui::crossterm::event::{KeyCode, KeyEvent};

use super::{Hint, HintContext, KeyMap, Modifiers};
use crate::app::Command;

/// Rows a page key moves the selection.
pub const PAGE_ROWS: isize = 10;

/// In the bests table, `↑` `↓` (or `k` `j`, `PgUp` `PgDn`, `Home` `End`)
/// scroll, and `Esc`, `b`, `q`, `Enter` or `Ctrl-B` go back. Only `Tab`
/// keeps its usual meaning; the settings keys do nothing here.
pub struct BestsKeys;

impl KeyMap for BestsKeys {
    fn command(&self, key: &KeyEvent) -> Option<Command> {
        let shortcut = Modifiers::of(key).shortcut;
        match key.code {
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

    fn hints(&self, _: &HintContext) -> Vec<Hint> {
        vec![
            Hint::new("↑↓", "scroll"),
            Hint::new("esc", "back"),
            Hint::new("tab", "new test"),
            Hint::new("^c", "quit"),
        ]
    }
}
