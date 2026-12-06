//! Number and date formatting for display.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use jiff::Timestamp;
use jiff::tz::TimeZone;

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

/// Formats Unix epoch milliseconds as a calendar date in `tz`, as
/// `YYYY-MM-DD`. A timestamp out of range shows as `?`.
pub fn date(epoch_ms: f64, tz: &TimeZone) -> String {
    Timestamp::from_millisecond(epoch_ms as i64)
        .map(|ts| ts.to_zoned_datetime(tz.clone()).date().to_string())
        .unwrap_or_else(|_| "?".to_owned())
}

/// Column headings for a table of personal bests.
pub const BEST_COLUMNS: [&str; 5] = ["test", "wpm", "raw", "acc", "date"];

/// One personal best as table cells, matching [`BEST_COLUMNS`].
pub fn best_cells(label: &str, best: &PersonalBest, tz: &TimeZone) -> [String; 5] {
    [
        label.to_owned(),
        whole(best.wpm),
        whole(best.raw_wpm),
        format!("{}%", whole(best.accuracy)),
        date(best.timestamp, tz),
    ]
}

/// A plain-text table of personal bests, for `wpm --stats`, with dates in
/// `tz`.
pub fn bests_table(bests: &BTreeMap<String, PersonalBest>, tz: &TimeZone) -> String {
    if bests.is_empty() {
        return "No personal bests yet. Finish a test to set one.\n".to_owned();
    }
    let width = bests.keys().map(String::len).max().unwrap_or(0).max(4);
    let row = |out: &mut String, [label, wpm, raw, acc, date]: [String; 5]| {
        let _ = writeln!(out, "{label:<width$}  {wpm:>5}  {raw:>5}  {acc:>5}  {date}");
    };
    let mut out = String::new();
    row(&mut out, BEST_COLUMNS.map(str::to_owned));
    for (label, best) in bests {
        row(&mut out, best_cells(label, best, tz));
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
    fn formats_dates_in_a_time_zone() {
        let utc = TimeZone::UTC;
        assert_eq!(date(0.0, &utc), "1970-01-01");
        assert_eq!(date(951_782_400_000.0, &utc), "2000-02-29");
        assert_eq!(date(-86_400_000.0, &utc), "1969-12-31");
        // 2026-12-06 04:38 UTC is still the evening of the 5th in New York.
        let utc_morning = 1_796_531_890_786.0;
        assert_eq!(date(utc_morning, &utc), "2026-12-06");
        let eastern = TimeZone::fixed(jiff::tz::offset(-5));
        assert_eq!(date(utc_morning, &eastern), "2026-12-05");
        assert_eq!(date(f64::MAX, &utc), "?");
    }

    #[test]
    fn tabulates_bests() {
        let mut bests = BTreeMap::new();
        assert!(bests_table(&bests, &TimeZone::UTC).contains("No personal bests"));
        bests.insert(
            "words 50 punctuation".to_owned(),
            PersonalBest {
                wpm: 81.6,
                raw_wpm: 90.2,
                accuracy: 96.4,
                timestamp: 0.0,
            },
        );
        let table = bests_table(&bests, &TimeZone::UTC);
        let lines: Vec<_> = table.lines().collect();
        assert_eq!(lines.len(), 2);
        assert!(lines[0].starts_with("test "));
        assert!(lines[1].starts_with("words 50 punctuation"));
        assert!(lines[1].contains("82") && lines[1].contains("90") && lines[1].contains("96%"));
        assert!(lines[1].ends_with("1970-01-01"));
    }
}
