//! Colours and styles. Named ANSI colours are used so the palette follows
//! the terminal's own theme, light or dark.

use ratatui::style::{Color, Modifier, Style};

/// Highlights: the counter, active settings and the headline numbers.
pub const ACCENT: Color = Color::Yellow;
/// Typed text, in the terminal's own foreground colour.
pub const TEXT: Color = Color::Reset;
/// Untyped text, labels and hints.
pub const SUB: Color = Color::DarkGray;
/// Mistyped letters.
pub const ERROR: Color = Color::Red;
/// Letters typed past the end of a word.
pub const EXTRA: Color = Color::Indexed(88);
/// The raw speed line in the chart.
pub const RAW: Color = Color::Gray;

pub fn accent() -> Style {
    Style::new().fg(ACCENT)
}

pub fn accent_bold() -> Style {
    accent().add_modifier(Modifier::BOLD)
}

pub fn text() -> Style {
    Style::new().fg(TEXT)
}

pub fn sub() -> Style {
    Style::new().fg(SUB)
}

pub fn error() -> Style {
    Style::new().fg(ERROR)
}

pub fn extra() -> Style {
    Style::new().fg(EXTRA)
}
