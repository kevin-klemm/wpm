//! The counter, live speed and progress bar around the text.

use ratatui::text::{Line, Span};

use super::format::{counter_text, whole};
use super::theme;
use crate::core::typing_test::TypingTest;

/// Live speed is hidden until this much time has passed: over the first
/// keystrokes a rate is noise (one word in 0.2 s reads as 300 wpm).
pub const LIVE_WPM_AFTER_MS: f64 = 1000.0;

/// The counter, then the live speed once there is enough time to measure.
pub fn status_line(test: &TypingTest) -> Line<'static> {
    let mut spans = vec![Span::styled(counter_text(test), theme::accent_bold())];
    if test.is_started() && test.elapsed_ms() >= LIVE_WPM_AFTER_MS {
        spans.push(Span::raw("  "));
        spans.push(Span::styled(
            format!("{} wpm", whole(test.live_wpm())),
            theme::sub(),
        ));
    }
    Line::from(spans)
}

/// A bar `width` cells wide, filled in proportion to `progress` (0..=1).
pub fn progress_line(progress: f64, width: u16) -> Line<'static> {
    let filled = (progress.clamp(0.0, 1.0) * f64::from(width)).round() as usize;
    Line::from(Span::styled("━".repeat(filled), theme::accent()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::clock::ManualClock;
    use crate::core::rules::ModeRules;
    use crate::core::settings::{Mode, TestSettings};
    use crate::core::text::sources::FixedSource;
    use std::rc::Rc;

    fn text(line: &Line) -> String {
        line.spans.iter().map(|s| s.content.as_ref()).collect()
    }

    #[test]
    fn shows_the_counter_then_live_speed() {
        let clock = ManualClock::new();
        let rules = ModeRules::for_settings(&TestSettings {
            mode: Mode::Words,
            ..TestSettings::default()
        });
        let mut test = TypingTest::new(
            rules,
            Box::new(FixedSource::new(["hello", "world"])),
            Rc::new(clock.clone()),
        );
        assert_eq!(text(&status_line(&test)), "0/2");
        "hello ".chars().for_each(|c| test.type_char(c));
        clock.advance(LIVE_WPM_AFTER_MS - 1.0);
        assert_eq!(text(&status_line(&test)), "1/2");
        clock.advance(6001.0 - LIVE_WPM_AFTER_MS);
        // 6 characters in 6 seconds is 12 wpm.
        assert_eq!(text(&status_line(&test)), "1/2  12 wpm");
    }

    #[test]
    fn fills_the_progress_bar_proportionally() {
        assert_eq!(text(&progress_line(0.0, 10)), "");
        assert_eq!(text(&progress_line(0.5, 10)), "━━━━━");
        assert_eq!(text(&progress_line(2.0, 4)), "━━━━");
    }
}
