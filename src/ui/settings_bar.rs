//! The row of options above the test: modifiers, mode, length and word list.

use ratatui::text::{Line, Span};

use super::theme;
use super::wrap::{Item, pack};
use crate::core::settings::{
    Language, Mode, QuoteLength, TIME_PRESETS, TestSettings, WORD_PRESETS,
};

/// One option in a group, and whether it is selected.
type Group = Vec<(String, bool)>;

/// The option groups to show for `s`, in display order. Groups a mode does
/// not use are left out, as webtype hides them.
pub fn groups(s: &TestSettings) -> Vec<Group> {
    let generated = s.mode.uses_generated_words();
    let mut groups = Vec::new();
    if generated {
        groups.push(vec![
            ("punctuation".to_owned(), s.punctuation),
            ("numbers".to_owned(), s.numbers),
        ]);
    }
    groups.push(
        Mode::ALL
            .iter()
            .map(|&m| (m.name().to_owned(), m == s.mode))
            .collect(),
    );
    match s.mode {
        Mode::Time => groups.push(presets(&TIME_PRESETS, s.seconds)),
        Mode::Words => groups.push(presets(&WORD_PRESETS, s.word_count)),
        Mode::Quote => groups.push(
            QuoteLength::ALL
                .iter()
                .map(|&q| (q.name().to_owned(), q == s.quote_length))
                .collect(),
        ),
        Mode::Zen => {}
    }
    if generated {
        groups.push(
            Language::ALL
                .iter()
                .map(|&l| (l.label().to_owned(), l == s.language))
                .collect(),
        );
    }
    groups
}

/// Presets for a length, plus the current value if it is a custom one from
/// the command line, so the bar always shows what is selected.
fn presets(values: &[u32], current: u32) -> Group {
    let mut group: Group = values
        .iter()
        .map(|&v| (v.to_string(), v == current))
        .collect();
    if !values.contains(&current) {
        group.push((current.to_string(), true));
    }
    group
}

/// Each group as styled text: selected options in the accent colour, the
/// rest dim.
fn group_items(s: &TestSettings) -> Vec<Item> {
    groups(s)
        .into_iter()
        .map(|group| {
            let mut spans = Vec::new();
            for (o, (label, active)) in group.into_iter().enumerate() {
                if o > 0 {
                    spans.push(Span::raw(" "));
                }
                let style = if active {
                    theme::accent()
                } else {
                    theme::sub()
                };
                spans.push(Span::styled(label, style));
            }
            spans
        })
        .collect()
}

/// The settings bar wrapped to `width`, breaking only between groups.
pub fn settings_lines(s: &TestSettings, width: usize) -> Vec<Line<'static>> {
    pack(group_items(s), &Span::styled(" │ ", theme::sub()), width)
}

/// The settings bar as one line, groups separated by a bar.
pub fn settings_line(s: &TestSettings) -> Line<'static> {
    settings_lines(s, usize::MAX)
        .into_iter()
        .next()
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(line: &Line) -> String {
        line.spans.iter().map(|s| s.content.as_ref()).collect()
    }

    fn active(s: &TestSettings) -> Vec<String> {
        groups(s)
            .into_iter()
            .flatten()
            .filter(|(_, on)| *on)
            .map(|(label, _)| label)
            .collect()
    }

    #[test]
    fn shows_every_group_for_generated_text() {
        let line = settings_line(&TestSettings::default());
        assert_eq!(
            text(&line),
            "punctuation numbers │ time words quote zen │ 15 30 60 120 │ english english 1k"
        );
        assert_eq!(active(&TestSettings::default()), ["time", "30", "english"]);
    }

    #[test]
    fn hides_modifiers_for_quotes_and_zen() {
        let quote = TestSettings {
            mode: Mode::Quote,
            ..TestSettings::default()
        };
        assert_eq!(
            text(&settings_line(&quote)),
            "time words quote zen │ short medium long all"
        );
        let zen = TestSettings {
            mode: Mode::Zen,
            ..TestSettings::default()
        };
        assert_eq!(text(&settings_line(&zen)), "time words quote zen");
    }

    #[test]
    fn highlights_active_modifiers_and_custom_lengths() {
        let s = TestSettings {
            mode: Mode::Words,
            word_count: 42,
            punctuation: true,
            ..TestSettings::default()
        };
        assert_eq!(active(&s), ["punctuation", "words", "42", "english"]);
        assert!(text(&settings_line(&s)).contains("100 42 │"));
    }
}
