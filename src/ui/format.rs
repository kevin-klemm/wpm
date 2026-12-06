//! Number and date formatting for display.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::core::typing_test::TypingTest;
use crate::storage::personal_bests::PersonalBest;

/// Rounds for display; speeds and percentages are shown as whole numbers.
pub fn whole(n: f64) -> String {
    format!("{:.0}", n.round())
}

/// Formats a duration as seconds with one decimal, e.g. `29.8s`.
pub fn seconds(ms: f64) -> String {
    format!("{:.1}s", ms / 1000.0)
}

/// The counter shown above the text: seconds left in a timed test, words
/// done in a finite one, and elapsed seconds while free typing.
pub fn counter_text(test: &TypingTest) -> String {
    if let Some(remaining) = test.remaining_ms() {
        return format!("{:.0}", (remaining / 1000.0).ceil());
    }
    if test.is_freeform() {
        return format!("{:.0}", (test.elapsed_ms() / 1000.0).floor());
    }
    format!("{}/{}", test.index(), test.words().len())
}

/// Formats Unix epoch milliseconds as a UTC calendar date, `YYYY-MM-DD`.
pub fn date(epoch_ms: f64) -> String {
    let days = (epoch_ms / 86_400_000.0).floor() as i64;
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02}")
}

/// Converts days since 1970-01-01 to a proleptic Gregorian date
/// (Howard Hinnant's `civil_from_days`).
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, m, d)
}

/// A plain-text table of personal bests, for `wpm --stats`.
pub fn bests_table(bests: &BTreeMap<String, PersonalBest>) -> String {
    if bests.is_empty() {
        return "No personal bests yet. Finish a test to set one.\n".to_owned();
    }
    let width = bests.keys().map(String::len).max().unwrap_or(0).max(4);
    let mut out = format!(
        "{:<width$}  {:>5}  {:>5}  {:>5}  {}\n",
        "test", "wpm", "raw", "acc", "date"
    );
    for (label, best) in bests {
        let _ = writeln!(
            out,
            "{:<width$}  {:>5}  {:>5}  {:>5}  {}",
            label,
            whole(best.wpm),
            whole(best.raw_wpm),
            format!("{}%", whole(best.accuracy)),
            date(best.timestamp),
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounds_to_whole_numbers() {
        assert_eq!(whole(87.4), "87");
        assert_eq!(whole(87.5), "88");
        assert_eq!(whole(0.0), "0");
    }

    #[test]
    fn formats_seconds() {
        assert_eq!(seconds(29_840.0), "29.8s");
        assert_eq!(seconds(0.0), "0.0s");
    }

    #[test]
    fn formats_dates() {
        assert_eq!(date(0.0), "1970-01-01");
        assert_eq!(date(951_782_400_000.0), "2000-02-29");
        assert_eq!(date(1_796_428_800_000.0), "2026-12-05");
        assert_eq!(date(-86_400_000.0), "1969-12-31");
    }

    #[test]
    fn tabulates_bests() {
        let mut bests = BTreeMap::new();
        assert!(bests_table(&bests).contains("No personal bests"));
        bests.insert(
            "words 50 punctuation".to_owned(),
            PersonalBest {
                wpm: 81.6,
                raw_wpm: 90.2,
                accuracy: 96.4,
                timestamp: 0.0,
            },
        );
        let table = bests_table(&bests);
        let lines: Vec<_> = table.lines().collect();
        assert_eq!(lines.len(), 2);
        assert!(lines[0].starts_with("test "));
        assert!(lines[1].starts_with("words 50 punctuation"));
        assert!(lines[1].contains("82") && lines[1].contains("90") && lines[1].contains("96%"));
        assert!(lines[1].ends_with("1970-01-01"));
    }
}
