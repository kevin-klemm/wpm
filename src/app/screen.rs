//! Which screen is showing, and what each screen shows.

use crate::core::bests::{PersonalBest, PersonalBestOutcome, PersonalBests};
use crate::core::text::quotes::Quote;
use crate::core::typing_test::TestStats;

/// The kind of screen showing, without its data: what key maps and hints
/// are chosen by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Test,
    Result,
    /// The personal bests table.
    Bests,
}

/// The screen showing, with the data only that screen has. Holding the data
/// inside the variant means a results screen always has a result and the
/// bests table always knows where to go back to.
#[derive(Debug, Clone, PartialEq)]
pub enum Screen {
    /// The test in progress, or about to start.
    Test,
    /// The results of the test just finished.
    Result(ResultModel),
    /// The personal bests table, over the screen it was opened from.
    Bests { view: BestsModel, back: Box<Screen> },
}

impl Screen {
    pub fn phase(&self) -> Phase {
        match self {
            Screen::Test => Phase::Test,
            Screen::Result(_) => Phase::Result,
            Screen::Bests { .. } => Phase::Bests,
        }
    }
}

/// Everything the results screen shows.
#[derive(Debug, Clone, PartialEq)]
pub struct ResultModel {
    pub label: String,
    pub stats: TestStats,
    pub quote: Option<Quote>,
    /// How the result compared with the personal best, or `None` if the
    /// result was not eligible.
    pub personal_best: Option<PersonalBestOutcome>,
}

/// Everything the personal bests screen shows: a snapshot of the bests
/// taken when it opened.
#[derive(Debug, Clone, PartialEq)]
pub struct BestsModel {
    /// Every best, ordered by label.
    pub entries: Vec<(String, PersonalBest)>,
    /// The row for the current configuration, if it has a best.
    pub current: Option<usize>,
    /// The highlighted row; the table scrolls to keep it in view.
    pub selected: usize,
}

impl BestsModel {
    /// A table of `bests`, starting on the row for `label` if there is one.
    pub fn new(bests: &PersonalBests, label: &str) -> Self {
        let entries: Vec<(String, PersonalBest)> = bests
            .iter()
            .map(|(l, best)| (l.to_owned(), *best))
            .collect();
        let current = entries.iter().position(|(l, _)| l == label);
        Self {
            entries,
            current,
            selected: current.unwrap_or(0),
        }
    }

    /// Moves the selection by `step` rows, stopping at either end.
    pub fn move_by(&mut self, step: isize) {
        let last = self.entries.len().saturating_sub(1);
        self.selected = self.selected.saturating_add_signed(step).min(last);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::bests::Candidate;
    use crate::core::scoring::CharBreakdown;

    fn bests(labels: &[&str]) -> PersonalBests {
        let mut bests = PersonalBests::new();
        for (i, label) in labels.iter().enumerate() {
            let wpm = 50.0 + i as f64;
            let c = Candidate {
                wpm,
                raw_wpm: wpm,
                accuracy: 100.0,
            };
            bests.submit(label, c, 0.0);
        }
        bests
    }

    fn result() -> ResultModel {
        ResultModel {
            label: "time 30".into(),
            stats: TestStats {
                duration_ms: 0.0,
                wpm: 0.0,
                raw_wpm: 0.0,
                accuracy: 0.0,
                consistency: 0.0,
                chars: CharBreakdown::default(),
                samples: Vec::new(),
            },
            quote: None,
            personal_best: None,
        }
    }

    #[test]
    fn each_screen_reports_its_phase() {
        assert_eq!(Screen::Test.phase(), Phase::Test);
        assert_eq!(Screen::Result(result()).phase(), Phase::Result);
        let view = BestsModel::new(&PersonalBests::new(), "time 30");
        let bests = Screen::Bests {
            view,
            back: Box::new(Screen::Test),
        };
        assert_eq!(bests.phase(), Phase::Bests);
    }

    #[test]
    fn starts_on_the_current_configuration() {
        let model = BestsModel::new(&bests(&["time 15", "time 30", "words 10"]), "time 30");
        assert_eq!(model.current, Some(1));
        assert_eq!(model.selected, 1);
        assert_eq!(model.entries[2].0, "words 10");
    }

    #[test]
    fn starts_at_the_top_without_a_current_best() {
        let model = BestsModel::new(&bests(&["time 15", "time 30"]), "zen");
        assert_eq!(model.current, None);
        assert_eq!(model.selected, 0);
    }

    #[test]
    fn moves_the_selection_within_bounds() {
        let mut model = BestsModel::new(&bests(&["a", "b", "c"]), "a");
        model.move_by(1);
        assert_eq!(model.selected, 1);
        model.move_by(isize::MAX);
        assert_eq!(model.selected, 2);
        model.move_by(-1);
        assert_eq!(model.selected, 1);
        model.move_by(isize::MIN);
        assert_eq!(model.selected, 0);
    }

    #[test]
    fn an_empty_table_keeps_the_selection_at_zero() {
        let mut model = BestsModel::new(&PersonalBests::new(), "a");
        model.move_by(3);
        assert_eq!(model.selected, 0);
    }
}
