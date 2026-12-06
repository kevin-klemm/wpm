//! Per-second speed samples, for the results chart and consistency.

use super::scoring::{CreditedChars, words_per_minute};

/// Speed over one slice of a test.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpeedSample {
    /// End of the slice, in seconds from the start of the test.
    pub second: f64,
    pub wpm: f64,
    pub raw: f64,
    /// Mistyped keys during the slice.
    pub errors: u32,
}

/// A trailing partial second shorter than this is folded into the previous
/// sample rather than plotted, since a rate over a sliver of time is noise.
pub const MIN_PARTIAL_MS: f64 = 500.0;

/// Turns running character totals into per-second speed samples.
///
/// The owner calls [`tick`](Self::tick) often; a sample is recorded for each
/// whole second that has passed, so a stalled loop leaves no gaps.
/// [`finish`](Self::finish) records the trailing partial second.
#[derive(Debug, Default)]
pub struct SpeedSampler {
    recorded: Vec<SpeedSample>,
    last_ms: f64,
    last_good: usize,
    last_raw: usize,
    pending_errors: u32,
}

impl SpeedSampler {
    pub fn samples(&self) -> &[SpeedSample] {
        &self.recorded
    }

    pub fn note_error(&mut self) {
        self.pending_errors += 1;
    }

    pub fn tick(&mut self, elapsed_ms: f64, counts: CreditedChars) {
        let whole_ms = (elapsed_ms / 1000.0).floor() * 1000.0;
        if whole_ms > self.last_ms {
            self.record(whole_ms, counts);
        }
    }

    pub fn finish(&mut self, elapsed_ms: f64, counts: CreditedChars) {
        self.tick(elapsed_ms, counts);
        let span = elapsed_ms - self.last_ms;
        if span >= MIN_PARTIAL_MS || (self.recorded.is_empty() && span > 0.0) {
            self.record(elapsed_ms, counts);
            return;
        }
        if let Some(last) = self.recorded.last_mut() {
            last.errors += self.pending_errors;
        }
        self.pending_errors = 0;
    }

    /// Records samples up to `until_ms`. When more than a second has passed
    /// since the last sample, the characters typed in between are spread
    /// evenly over each missed second, and the errors go to the final one.
    fn record(&mut self, until_ms: f64, counts: CreditedChars) {
        let span = until_ms - self.last_ms;
        let delta = |now: usize, before: usize| now as f64 - before as f64;
        let wpm = words_per_minute(delta(counts.good, self.last_good), span).max(0.0);
        let raw = words_per_minute(delta(counts.raw, self.last_raw), span).max(0.0);

        let mut t = self.last_ms + 1000.0;
        while t < until_ms {
            self.recorded.push(SpeedSample {
                second: t / 1000.0,
                wpm,
                raw,
                errors: 0,
            });
            t += 1000.0;
        }
        self.recorded.push(SpeedSample {
            second: until_ms / 1000.0,
            wpm,
            raw,
            errors: self.pending_errors,
        });

        self.last_ms = until_ms;
        self.last_good = counts.good;
        self.last_raw = counts.raw;
        self.pending_errors = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn counts(good: usize, raw: usize) -> CreditedChars {
        CreditedChars { good, raw }
    }

    #[test]
    fn records_one_sample_per_whole_second() {
        let mut s = SpeedSampler::default();
        s.tick(400.0, counts(2, 2));
        assert!(s.samples().is_empty());
        s.tick(1000.0, counts(5, 5));
        s.tick(1500.0, counts(7, 7));
        s.tick(2000.0, counts(10, 12));
        let secs: Vec<f64> = s.samples().iter().map(|x| x.second).collect();
        assert_eq!(secs, [1.0, 2.0]);
        assert_eq!(s.samples()[0].wpm, 60.0);
        assert_eq!(s.samples()[1].raw, 84.0);
    }

    #[test]
    fn spreads_a_stall_over_the_missed_seconds() {
        let mut s = SpeedSampler::default();
        s.note_error();
        s.tick(3000.0, counts(15, 15));
        let samples = s.samples();
        assert_eq!(samples.len(), 3);
        assert!(samples.iter().all(|x| x.wpm == 60.0));
        assert_eq!(
            samples.iter().map(|x| x.errors).collect::<Vec<_>>(),
            [0, 0, 1]
        );
    }

    #[test]
    fn records_a_long_trailing_partial_second() {
        let mut s = SpeedSampler::default();
        s.tick(1000.0, counts(5, 5));
        s.finish(1600.0, counts(8, 8));
        assert_eq!(s.samples().last().map(|x| x.second), Some(1.6));
    }

    #[test]
    fn folds_a_short_trailing_partial_second_into_the_last() {
        let mut s = SpeedSampler::default();
        s.tick(1000.0, counts(5, 5));
        s.note_error();
        s.finish(1200.0, counts(6, 6));
        assert_eq!(s.samples().len(), 1);
        assert_eq!(s.samples()[0].errors, 1);
    }

    #[test]
    fn keeps_a_sub_second_test() {
        let mut s = SpeedSampler::default();
        s.finish(300.0, counts(3, 3));
        assert_eq!(s.samples().len(), 1);
        assert_eq!(s.samples()[0].second, 0.3);
    }

    #[test]
    fn never_reports_negative_speed() {
        let mut s = SpeedSampler::default();
        s.tick(1000.0, counts(10, 10));
        s.tick(2000.0, counts(4, 12));
        assert_eq!(s.samples()[1].wpm, 0.0);
    }
}
