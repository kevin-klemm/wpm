//! The personal bests screen: every configuration's best, as a table.

use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Flex, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::{
    Cell, HighlightSpacing, Paragraph, Row, StatefulWidget, Table, TableState, Widget, Wrap,
};

use jiff::tz::TimeZone;

use super::format::{BEST_COLUMNS, best_cells};
use super::theme;
use crate::app::BestsModel;

/// Marks the selected row.
const SELECTED: &str = "▸ ";
/// Space between columns.
const SPACING: u16 = 2;
/// Widths of the wpm, raw, acc and date columns.
const NUMBER_WIDTHS: [u16; 4] = [5, 5, 5, 10];

/// Draws a [`BestsModel`]: the current configuration in the accent colour,
/// the selected row marked and kept in view.
pub struct BestsView<'a> {
    model: &'a BestsModel,
    tz: TimeZone,
}

impl<'a> BestsView<'a> {
    /// A view showing dates in the system's time zone.
    pub fn new(model: &'a BestsModel) -> Self {
        Self {
            model,
            tz: TimeZone::system(),
        }
    }

    /// Shows dates in `tz` instead.
    pub fn time_zone(mut self, tz: TimeZone) -> Self {
        self.tz = tz;
        self
    }
}

impl Widget for BestsView<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let [title, _, body] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Fill(1),
        ])
        .areas(area);
        Line::styled("personal bests", theme::accent_bold())
            .centered()
            .render(title, buf);

        if self.model.entries.is_empty() {
            Paragraph::new("No personal bests yet. Finish a test to set one.")
                .style(theme::sub())
                .centered()
                .wrap(Wrap { trim: true })
                .render(body, buf);
            return;
        }

        let label_width = self
            .model
            .entries
            .iter()
            .map(|(label, _)| label.chars().count())
            .chain([BEST_COLUMNS[0].len()])
            .max()
            .unwrap_or(0) as u16;
        let widths: Vec<Constraint> = std::iter::once(label_width)
            .chain(NUMBER_WIDTHS)
            .map(Constraint::Length)
            .collect();
        let table_width = SELECTED.chars().count() as u16
            + label_width
            + NUMBER_WIDTHS.iter().sum::<u16>()
            + SPACING * NUMBER_WIDTHS.len() as u16;
        let [column] = Layout::horizontal([Constraint::Max(table_width)])
            .flex(Flex::Center)
            .areas(body);

        let rows = self
            .model
            .entries
            .iter()
            .enumerate()
            .map(|(i, (label, best))| {
                let style = if Some(i) == self.model.current {
                    theme::accent()
                } else {
                    theme::text()
                };
                Row::new(cells(best_cells(label, best, &self.tz))).style(style)
            });
        let table = Table::new(rows, widths)
            .header(Row::new(cells(BEST_COLUMNS.map(str::to_owned))).style(theme::sub()))
            .column_spacing(SPACING)
            .highlight_symbol(SELECTED)
            .highlight_spacing(HighlightSpacing::Always)
            .row_highlight_style(Style::new().add_modifier(Modifier::BOLD));
        let mut state = TableState::default().with_selected(Some(self.model.selected));
        StatefulWidget::render(table, column, buf, &mut state);
    }
}

/// The label left-aligned, the numbers and date right-aligned.
fn cells(values: [String; 5]) -> Vec<Cell<'static>> {
    values
        .into_iter()
        .enumerate()
        .map(|(i, v)| {
            let line = Line::from(v);
            Cell::from(if i == 0 { line } else { line.right_aligned() })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::personal_bests::PersonalBest;

    fn best(wpm: f64) -> PersonalBest {
        PersonalBest {
            wpm,
            raw_wpm: wpm + 5.0,
            accuracy: 97.0,
            timestamp: 0.0,
        }
    }

    fn model(labels: &[&str], current: Option<usize>, selected: usize) -> BestsModel {
        BestsModel {
            entries: labels
                .iter()
                .enumerate()
                .map(|(i, l)| ((*l).to_owned(), best(60.0 + i as f64)))
                .collect(),
            current,
            selected,
        }
    }

    fn render(model: &BestsModel, height: u16) -> Buffer {
        let area = Rect::new(0, 0, 60, height);
        let mut buf = Buffer::empty(area);
        BestsView::new(model)
            .time_zone(TimeZone::UTC)
            .render(area, &mut buf);
        buf
    }

    fn rows(buf: &Buffer) -> Vec<String> {
        (0..buf.area.height)
            .map(|y| {
                (0..buf.area.width)
                    .map(|x| buf[(x, y)].symbol().to_owned())
                    .collect::<String>()
            })
            .collect()
    }

    fn row_with<'a>(rows: &'a [String], text: &str) -> (usize, &'a String) {
        rows.iter()
            .enumerate()
            .find(|(_, r)| r.contains(text))
            .unwrap_or_else(|| panic!("no row with {text:?} in {rows:#?}"))
    }

    #[test]
    fn lists_every_best_under_a_header() {
        let m = model(&["time 30", "words 50 punctuation"], Some(0), 0);
        let out = rows(&render(&m, 10));
        assert!(out[0].contains("personal bests"));
        let (_, header) = row_with(&out, "test");
        assert!(header.contains("wpm") && header.contains("acc") && header.contains("date"));
        let (_, first) = row_with(&out, "time 30");
        assert!(first.contains("60") && first.contains("65") && first.contains("97%"));
        assert!(first.contains("1970-01-01"));
        row_with(&out, "words 50 punctuation");
    }

    #[test]
    fn marks_the_selection_and_highlights_the_current_configuration() {
        let m = model(&["time 15", "time 30"], Some(1), 0);
        let buf = render(&m, 10);
        let out = rows(&buf);
        let (selected, line) = row_with(&out, "time 15");
        assert!(line.contains(SELECTED.trim()));
        let (current, line) = row_with(&out, "time 30");
        assert!(!line.contains(SELECTED.trim()));
        let x = line.find("time 30").unwrap() as u16;
        assert_eq!(buf[(x, current as u16)].fg, theme::ACCENT);
        let x = out[selected].find("time 15").unwrap() as u16;
        assert_ne!(buf[(x, selected as u16)].fg, theme::ACCENT);
    }

    #[test]
    fn scrolls_to_keep_the_selection_in_view() {
        let labels: Vec<String> = (1..=30).map(|n| format!("words {n}")).collect();
        let refs: Vec<&str> = labels.iter().map(String::as_str).collect();
        let m = model(&refs, None, 29);
        let out = rows(&render(&m, 10));
        let (_, line) = row_with(&out, "words 30");
        assert!(line.contains(SELECTED.trim()));
        assert!(!out.iter().any(|r| r.contains("words 1 ")));
    }

    #[test]
    fn says_so_when_there_are_no_bests() {
        let m = model(&[], None, 0);
        let out = rows(&render(&m, 6)).join("\n");
        assert!(out.contains("No personal bests yet"), "{out}");
    }
}
