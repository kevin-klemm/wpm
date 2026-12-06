//! What makes each mode different, expressed as data.

use super::settings::{Mode, TestSettings};

/// The behaviour that distinguishes one mode from another, so the engine
/// never has to branch on a mode's name.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModeRules {
    /// How long the test runs, or `None` for a test with no time limit.
    pub time_limit_ms: Option<f64>,
    /// Whether typing the last word of the text ends the test.
    pub ends_with_text: bool,
    /// Free typing with no target text: every keystroke counts as correct.
    pub freeform: bool,
}

impl ModeRules {
    /// Derives the engine rules for a configuration.
    pub fn for_settings(settings: &TestSettings) -> Self {
        match settings.mode {
            Mode::Time => Self {
                time_limit_ms: Some(f64::from(settings.seconds) * 1000.0),
                ends_with_text: false,
                freeform: false,
            },
            Mode::Words | Mode::Quote => Self {
                time_limit_ms: None,
                ends_with_text: true,
                freeform: false,
            },
            Mode::Zen => Self {
                time_limit_ms: None,
                ends_with_text: false,
                freeform: true,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules(mode: Mode) -> ModeRules {
        ModeRules::for_settings(&TestSettings {
            mode,
            seconds: 60,
            ..TestSettings::default()
        })
    }

    #[test]
    fn time_mode_has_a_limit_and_endless_text() {
        let r = rules(Mode::Time);
        assert_eq!(r.time_limit_ms, Some(60_000.0));
        assert!(!r.ends_with_text && !r.freeform);
    }

    #[test]
    fn words_and_quote_end_with_their_text() {
        for mode in [Mode::Words, Mode::Quote] {
            let r = rules(mode);
            assert_eq!(r.time_limit_ms, None);
            assert!(r.ends_with_text && !r.freeform);
        }
    }

    #[test]
    fn zen_is_untimed_free_typing() {
        let r = rules(Mode::Zen);
        assert_eq!(r.time_limit_ms, None);
        assert!(!r.ends_with_text && r.freeform);
    }
}
