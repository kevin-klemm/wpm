//! Draws the application with ratatui.
//!
//! Each module owns one piece of the screen and is a pure function of the
//! state it is given, apart from [`words::WordsView`], which remembers its
//! scroll position between frames.

pub mod bests;
pub mod format;
pub mod result;
pub mod settings_bar;
pub mod status;
pub mod theme;
pub mod words;
pub mod wrap;

use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Flex, Layout, Position, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget, Wrap};

use crate::app::{App, Phase};
use crate::core::settings::Mode;
use bests::BestsView;
use result::ResultView;
use words::{VISIBLE_LINES, WordsView};
use wrap::pack;

/// The widest the text column grows, for comfortable reading.
pub const MAX_WIDTH: u16 = 80;
/// Below this size there is no room to type.
pub const MIN_WIDTH: u16 = 30;
pub const MIN_HEIGHT: u16 = 10;

/// The drawing state kept between frames.
#[derive(Debug, Default)]
pub struct Ui {
    words: WordsView,
    generation: Option<u64>,
}

impl Ui {
    pub fn new() -> Self {
        Self::default()
    }

    /// Draws one frame and places the terminal cursor at the caret.
    pub fn draw(&mut self, frame: &mut Frame, app: &App) {
        let area = frame.area();
        if let Some(caret) = self.render(app, area, frame.buffer_mut()) {
            frame.set_cursor_position(caret);
        }
    }

    /// Renders into `buf` and returns where the caret goes, if anywhere.
    pub fn render(&mut self, app: &App, area: Rect, buf: &mut Buffer) -> Option<Position> {
        if self.generation != Some(app.generation()) {
            self.words.reset();
            self.generation = Some(app.generation());
        }
        if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
            Paragraph::new("terminal too small")
                .style(theme::sub())
                .centered()
                .wrap(Wrap { trim: true })
                .render(area, buf);
            return None;
        }

        let column = column(area);
        let width = usize::from(column.width);
        let footer_lines = hints(app, width);
        let [header, body, footer] = Layout::vertical([
            Constraint::Length(2),
            Constraint::Fill(1),
            Constraint::Length(footer_lines.len().min(2) as u16),
        ])
        .areas(column);

        // The controls fade while typing, as in webtype.
        if !app.is_running() {
            Paragraph::new(settings_bar::settings_lines(app.settings(), width))
                .centered()
                .render(header, buf);
        }
        Paragraph::new(footer_lines).centered().render(footer, buf);

        match (app.phase(), app.result(), app.bests()) {
            (Phase::Bests, _, Some(model)) => {
                BestsView::new(model).render(body, buf);
                None
            }
            (Phase::Result, Some(model), _) => {
                ResultView::new(model).render(body, buf);
                None
            }
            _ => self.render_test(app, body, buf),
        }
    }

    fn render_test(&mut self, app: &App, body: Rect, buf: &mut Buffer) -> Option<Position> {
        let test = app.test();
        let [status, _, text, _, progress] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(VISIBLE_LINES as u16),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .flex(Flex::Center)
        .areas(body);

        status::status_line(test).render(status, buf);
        status::progress_line(test.progress(), progress.width).render(progress, buf);
        self.words
            .render(test.words(), test.index(), test.is_freeform(), text, buf)
    }
}

/// The centred text column, with a one-cell margin around it.
fn column(area: Rect) -> Rect {
    let inner = Rect {
        x: area.x + 1,
        y: area.y + 1,
        width: area.width.saturating_sub(2),
        height: area.height.saturating_sub(2),
    };
    let [column] = Layout::horizontal([Constraint::Max(MAX_WIDTH)])
        .flex(Flex::Center)
        .areas(inner);
    column
}

/// Key hints for what can be done right now, wrapped to `width` between
/// hints.
pub fn hints(app: &App, width: usize) -> Vec<Line<'static>> {
    let mode = app.settings().mode;
    let mut keys: Vec<(&str, &str)> = Vec::new();
    match app.phase() {
        Phase::Result => {
            keys.extend([
                ("enter", "next test"),
                ("r", "repeat"),
                ("b", "bests"),
                ("←→↑↓", "settings"),
            ]);
            keys.push(("q", "quit"));
        }
        Phase::Test if app.is_running() => {
            keys.push(("tab", "restart"));
            if mode == Mode::Zen {
                keys.push(("esc", "finish"));
            }
        }
        Phase::Test => {
            keys.push(("←→", "mode"));
            if mode != Mode::Zen {
                keys.push(("↑↓", "length"));
            }
            if mode.uses_generated_words() {
                keys.extend([("^p", "punct"), ("^n", "nums"), ("^l", "list")]);
            }
            keys.extend([("^b", "bests"), ("tab", "restart"), ("^c", "quit")]);
        }
        Phase::Bests => {
            keys.extend([
                ("↑↓", "scroll"),
                ("esc", "back"),
                ("tab", "new test"),
                ("^c", "quit"),
            ]);
        }
    }
    let items = keys
        .into_iter()
        .map(|(key, action)| {
            vec![
                Span::styled(key.to_owned(), theme::text()),
                Span::styled(format!(" {action}"), theme::sub()),
            ]
        })
        .collect();
    pack(items, &Span::raw("  "), width)
}
