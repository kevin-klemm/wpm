//! The results screen: headline speed, the supporting numbers and a chart.

use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::symbols::Marker;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Axis, Chart, Dataset, GraphType, LegendPosition, Paragraph, Widget, Wrap};

use super::format::{seconds, whole};
use super::theme;
use crate::app::ResultModel;
use crate::core::sampler::SpeedSample;
use crate::storage::personal_bests::PersonalBestOutcome;

/// Draws a [`ResultModel`].
pub struct ResultView<'a> {
    model: &'a ResultModel,
}

impl<'a> ResultView<'a> {
    pub fn new(model: &'a ResultModel) -> Self {
        Self { model }
    }
}

impl Widget for ResultView<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let [headline, _, details, best, source, _, chart] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(2),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(0),
        ])
        .areas(area);

        let stats = &self.model.stats;
        headline_line(stats.wpm, stats.accuracy)
            .centered()
            .render(headline, buf);
        Paragraph::new(details_line(self.model))
            .centered()
            .wrap(Wrap { trim: true })
            .render(details, buf);
        if let Some(line) = self
            .model
            .personal_best
            .as_ref()
            .and_then(personal_best_line)
        {
            line.centered().render(best, buf);
        }
        if let Some(quote) = self.model.quote.as_ref().filter(|q| !q.source.is_empty()) {
            Line::styled(
                format!("— {}", quote.source),
                theme::sub().add_modifier(Modifier::ITALIC),
            )
            .centered()
            .render(source, buf);
        }
        render_chart(&stats.samples, chart, buf);
    }
}

fn headline_line(wpm: f64, accuracy: f64) -> Line<'static> {
    Line::from(vec![
        Span::styled(whole(wpm), theme::accent_bold()),
        Span::styled(" wpm", theme::sub()),
        Span::raw("    "),
        Span::styled(format!("{}%", whole(accuracy)), theme::accent_bold()),
        Span::styled(" acc", theme::sub()),
    ])
}

fn details_line(model: &ResultModel) -> Line<'static> {
    let s = &model.stats;
    let c = s.chars;
    let items = [
        ("test", model.label.clone()),
        ("raw", whole(s.raw_wpm)),
        ("consistency", format!("{}%", whole(s.consistency))),
        (
            "characters",
            format!("{}/{}/{}/{}", c.correct, c.incorrect, c.extra, c.missed),
        ),
        ("time", seconds(s.duration_ms)),
    ];
    let mut spans = Vec::new();
    for (i, (label, value)) in items.into_iter().enumerate() {
        if i > 0 {
            spans.push(Span::raw("   "));
        }
        spans.push(Span::styled(format!("{label} "), theme::sub()));
        spans.push(Span::styled(value, theme::text()));
    }
    Line::from(spans)
}

/// The personal best line: a new best, or the best to beat.
fn personal_best_line(outcome: &PersonalBestOutcome) -> Option<Line<'static>> {
    match (outcome.is_new_best, outcome.previous) {
        (true, previous) => {
            let was = previous.map_or(String::new(), |p| format!(" (was {} wpm)", whole(p.wpm)));
            Some(Line::styled(
                format!("★ new personal best{was}"),
                theme::accent(),
            ))
        }
        (false, Some(p)) => Some(Line::styled(
            format!("personal best: {} wpm", whole(p.wpm)),
            theme::sub(),
        )),
        (false, None) => None,
    }
}

/// Picks a round step (1, 2 or 5 times a power of ten) that splits `max`
/// into roughly `target` intervals.
pub fn nice_step(max: f64, target: f64) -> f64 {
    if max <= 0.0 {
        return 1.0;
    }
    let rough = max / target;
    let magnitude = 10f64.powf(rough.log10().floor());
    let residual = rough / magnitude;
    let factor = match residual {
        r if r <= 1.0 => 1.0,
        r if r <= 2.0 => 2.0,
        r if r <= 5.0 => 5.0,
        _ => 10.0,
    };
    (factor * magnitude).max(1.0)
}

/// The top of the speed axis: the fastest sample rounded up to a round step.
pub fn axis_max(samples: &[SpeedSample]) -> f64 {
    let fastest = samples
        .iter()
        .map(|s| s.wpm.max(s.raw))
        .fold(0.0, f64::max)
        .max(10.0);
    let step = nice_step(fastest, 4.0);
    (fastest / step).ceil() * step
}

/// Speed per second: net in the accent colour, raw dimmer, and errors as
/// red points on the raw line.
fn render_chart(samples: &[SpeedSample], area: Rect, buf: &mut Buffer) {
    if samples.is_empty() || area.height < 5 || area.width < 20 {
        return;
    }
    let point = |f: fn(&SpeedSample) -> f64| -> Vec<(f64, f64)> {
        samples.iter().map(|s| (s.second, f(s))).collect()
    };
    let wpm = point(|s| s.wpm);
    let raw = point(|s| s.raw);
    let errors: Vec<(f64, f64)> = samples
        .iter()
        .filter(|s| s.errors > 0)
        .map(|s| (s.second, s.raw))
        .collect();

    let line = if samples.len() > 1 {
        GraphType::Line
    } else {
        GraphType::Scatter
    };
    let first = samples.first().map_or(0.0, |s| s.second);
    let last = samples.last().map_or(1.0, |s| s.second);
    let x_min = first.min(1.0);
    let x_max = last.max(x_min + 1.0);
    let y_max = axis_max(samples);
    let label = |v: f64| Span::styled(format!("{v:.0}"), theme::sub());

    let datasets = vec![
        Dataset::default()
            .name("raw")
            .marker(Marker::Braille)
            .graph_type(line)
            .style(Style::new().fg(theme::RAW))
            .data(&raw),
        Dataset::default()
            .name("wpm")
            .marker(Marker::Braille)
            .graph_type(line)
            .style(theme::accent())
            .data(&wpm),
        Dataset::default()
            .name("errors")
            .marker(Marker::Dot)
            .graph_type(GraphType::Scatter)
            .style(theme::error())
            .data(&errors),
    ];
    Chart::new(datasets)
        .x_axis(
            Axis::default()
                .style(theme::sub())
                .bounds([x_min, x_max])
                .labels([label(x_min), label((x_min + x_max) / 2.0), label(x_max)]),
        )
        .y_axis(
            Axis::default()
                .style(theme::sub())
                .bounds([0.0, y_max])
                .labels([label(0.0), label(y_max / 2.0), label(y_max)]),
        )
        .legend_position(Some(LegendPosition::TopLeft))
        .hidden_legend_constraints((Constraint::Ratio(1, 1), Constraint::Ratio(1, 1)))
        .render(area, buf);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::scoring::CharBreakdown;
    use crate::core::text::quotes::Quote;
    use crate::core::typing_test::TestStats;
    use crate::storage::personal_bests::PersonalBest;

    fn text(line: &Line) -> String {
        line.spans.iter().map(|s| s.content.as_ref()).collect()
    }

    fn best(wpm: f64) -> PersonalBest {
        PersonalBest {
            wpm,
            raw_wpm: wpm,
            accuracy: 100.0,
            timestamp: 0.0,
        }
    }

    fn sample(second: f64, wpm: f64, errors: u32) -> SpeedSample {
        SpeedSample {
            second,
            wpm,
            raw: wpm + 4.0,
            errors,
        }
    }

    fn model() -> ResultModel {
        ResultModel {
            label: "time 15".into(),
            stats: TestStats {
                duration_ms: 15_000.0,
                wpm: 72.4,
                raw_wpm: 80.0,
                accuracy: 95.6,
                consistency: 81.2,
                chars: CharBreakdown {
                    correct: 90,
                    incorrect: 3,
                    extra: 1,
                    missed: 2,
                },
                samples: (1..=15)
                    .map(|s| sample(f64::from(s), 70.0, s % 4))
                    .collect(),
            },
            quote: Some(Quote {
                text: "x".into(),
                source: "somebody".into(),
            }),
            personal_best: Some(PersonalBestOutcome {
                is_new_best: true,
                previous: Some(best(65.0)),
            }),
        }
    }

    fn screen(model: &ResultModel) -> String {
        let area = Rect::new(0, 0, 80, 20);
        let mut buf = Buffer::empty(area);
        ResultView::new(model).render(area, &mut buf);
        (0..area.height)
            .map(|y| {
                (0..area.width)
                    .map(|x| buf[(x, y)].symbol().to_owned())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn shows_the_numbers_best_and_source() {
        let out = screen(&model());
        assert!(out.contains("72 wpm"), "{out}");
        assert!(out.contains("96% acc"));
        assert!(out.contains("test time 15"));
        assert!(out.contains("raw 80"));
        assert!(out.contains("consistency 81%"));
        assert!(out.contains("characters 90/3/1/2"));
        assert!(out.contains("time 15.0s"));
        assert!(out.contains("★ new personal best (was 65 wpm)"));
        assert!(out.contains("— somebody"));
        assert!(
            out.contains("wpm") && out.contains("errors"),
            "legend: {out}"
        );
    }

    #[test]
    fn describes_personal_bests() {
        let first = PersonalBestOutcome {
            is_new_best: true,
            previous: None,
        };
        assert_eq!(
            text(&personal_best_line(&first).unwrap()),
            "★ new personal best"
        );
        let slower = PersonalBestOutcome {
            is_new_best: false,
            previous: Some(best(99.6)),
        };
        assert_eq!(
            text(&personal_best_line(&slower).unwrap()),
            "personal best: 100 wpm"
        );
        let none = PersonalBestOutcome {
            is_new_best: false,
            previous: None,
        };
        assert!(personal_best_line(&none).is_none());
    }

    #[test]
    fn copes_without_samples_best_or_source() {
        let mut m = model();
        m.stats.samples.clear();
        m.personal_best = None;
        m.quote = None;
        let out = screen(&m);
        assert!(out.contains("72 wpm"));
        assert!(!out.contains("personal best"));
        assert!(!out.contains('—'));
    }

    #[test]
    fn picks_round_axis_steps() {
        assert_eq!(nice_step(0.0, 4.0), 1.0);
        assert_eq!(nice_step(100.0, 4.0), 50.0);
        assert_eq!(nice_step(73.0, 4.0), 20.0);
        assert_eq!(nice_step(7.0, 4.0), 2.0);
        assert_eq!(axis_max(&[sample(1.0, 73.0, 0)]), 80.0);
        assert_eq!(axis_max(&[]), 10.0);
    }
}
