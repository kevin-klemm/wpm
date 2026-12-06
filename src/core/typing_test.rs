//! The typing test state machine: keystrokes in, typed text and stats out.

use std::rc::Rc;

use super::clock::Clock;
use super::rules::ModeRules;
use super::sampler::{SpeedSample, SpeedSampler};
use super::scoring::{self, CharBreakdown, CreditedChars};
use super::text::sources::TextSource;
use super::word::Word;

/// How many characters may be typed past the end of a word, so a stuck key
/// cannot push the rest of the line out of view.
pub const MAX_EXTRA_CHARS: usize = 10;

/// Fetch more words once the cursor is this close to the end of the buffer.
pub const REFILL_THRESHOLD: usize = 20;

/// The numbers for a test.
#[derive(Debug, Clone, PartialEq)]
pub struct TestStats {
    pub duration_ms: f64,
    /// Net speed: correctly typed words only.
    pub wpm: f64,
    /// Gross speed: everything typed.
    pub raw_wpm: f64,
    /// Correct keystrokes as a percentage of all keystrokes.
    pub accuracy: f64,
    /// How even the per-second raw speed was, 0..=100.
    pub consistency: f64,
    pub chars: CharBreakdown,
    pub samples: Vec<SpeedSample>,
}

/// A single typing test. It knows nothing about the terminal; the app feeds
/// it commands and reads its state back.
///
/// The clock starts on the first keystroke. A timed test is over once its
/// limit passes, even if nobody calls [`finish`](Self::finish): any later
/// command finishes it, and its duration is capped at the limit.
pub struct TypingTest {
    rules: ModeRules,
    source: Box<dyn TextSource>,
    clock: Rc<dyn Clock>,
    words: Vec<Word>,
    idx: usize,
    start_ms: Option<f64>,
    end_ms: Option<f64>,
    // Keystroke tallies drive accuracy. They count what was pressed, not what
    // survives on screen, so correcting a typo does not erase it.
    keystrokes: u32,
    correct_keys: u32,
    sampler: SpeedSampler,
}

impl TypingTest {
    pub fn new(rules: ModeRules, mut source: Box<dyn TextSource>, clock: Rc<dyn Clock>) -> Self {
        let mut words: Vec<Word> = source.initial().iter().map(|t| Word::new(t)).collect();
        if words.is_empty() {
            words.push(Word::default());
        }
        Self {
            rules,
            source,
            clock,
            words,
            idx: 0,
            start_ms: None,
            end_ms: None,
            keystrokes: 0,
            correct_keys: 0,
            sampler: SpeedSampler::default(),
        }
    }

    /// The words so far, with what has been typed against each.
    pub fn words(&self) -> &[Word] {
        &self.words
    }

    /// Position of the word being typed.
    pub fn index(&self) -> usize {
        self.idx
    }

    pub fn rules(&self) -> ModeRules {
        self.rules
    }

    pub fn is_started(&self) -> bool {
        self.start_ms.is_some()
    }

    pub fn is_finished(&self) -> bool {
        self.end_ms.is_some()
    }

    /// Whether this is free typing with no target text.
    pub fn is_freeform(&self) -> bool {
        self.rules.freeform
    }

    /// Time since the first keystroke, frozen once the test ends.
    pub fn elapsed_ms(&self) -> f64 {
        let Some(start) = self.start_ms else {
            return 0.0;
        };
        let end = self.end_ms.unwrap_or_else(|| self.clock.now_ms());
        let elapsed = end - start;
        self.rules
            .time_limit_ms
            .map_or(elapsed, |limit| elapsed.min(limit))
    }

    /// Time left in a timed test, or `None` for an untimed one.
    pub fn remaining_ms(&self) -> Option<f64> {
        self.rules
            .time_limit_ms
            .map(|limit| (limit - self.elapsed_ms()).max(0.0))
    }

    /// How far through the test we are, from 0 to 1. Free typing stays at 0.
    pub fn progress(&self) -> f64 {
        if let Some(limit) = self.rules.time_limit_ms {
            return self.elapsed_ms() / limit;
        }
        if self.rules.ends_with_text {
            return self.idx as f64 / self.words.len() as f64;
        }
        0.0
    }

    /// Whether a running timed test has reached its limit.
    pub fn is_expired(&self) -> bool {
        !self.is_finished() && self.is_started() && self.remaining_ms() == Some(0.0)
    }

    /// Current net speed, for the live display.
    pub fn live_wpm(&self) -> f64 {
        scoring::words_per_minute(self.counts().good as f64, self.elapsed_ms())
    }

    /// Every target word, for repeating the test over the same text.
    pub fn targets(&self) -> Vec<String> {
        self.words.iter().map(Word::target_string).collect()
    }

    /// Applies one typed character. A space commits the current word.
    pub fn type_char(&mut self, c: char) {
        if self.settle() {
            return;
        }
        if c == ' ' {
            self.space();
            return;
        }
        self.begin();

        let word = &mut self.words[self.idx];
        if self.rules.freeform {
            word.push(c);
            self.keystrokes += 1;
            self.correct_keys += 1;
            return;
        }
        if word.typed().len() >= word.target().len() + MAX_EXTRA_CHARS {
            return;
        }

        self.keystrokes += 1;
        if word.target().get(word.typed().len()) == Some(&c) {
            self.correct_keys += 1;
        } else {
            self.sampler.note_error();
        }
        word.push(c);
        let correct = word.is_correct();

        // A finite test ends on the last character of the last word rather
        // than waiting for a trailing space.
        if self.rules.ends_with_text && self.is_last_word() && correct {
            self.finish();
        }
    }

    /// Commits the current word and moves to the next.
    pub fn space(&mut self) {
        if self.settle() {
            return;
        }
        let word = &self.words[self.idx];
        // A space before anything has been typed is ignored, so a stray press
        // at the start of a word does not register as an error.
        if !word.is_started() {
            return;
        }
        let correct = word.is_correct();
        self.begin();

        self.keystrokes += 1;
        if correct || self.rules.freeform {
            self.correct_keys += 1;
        } else {
            self.sampler.note_error();
        }

        if self.is_last_word() {
            if self.rules.ends_with_text {
                self.finish();
                return;
            }
            let more = self.source.more();
            self.append(more);
            if self.is_last_word() {
                if !self.rules.freeform {
                    self.finish();
                    return;
                }
                self.words.push(Word::default());
            }
        }
        self.idx += 1;
        self.refill();
    }

    /// Deletes the last typed character. From the start of a word it steps
    /// back into the previous word, but only if that word contains a
    /// mistake: a word typed correctly stays committed.
    pub fn backspace(&mut self) {
        if self.settle() {
            return;
        }
        if !self.words[self.idx].is_started() {
            self.step_back();
        }
        self.words[self.idx].pop();
    }

    /// Clears the current word, or the previous one if the current is empty.
    pub fn delete_word(&mut self) {
        if self.settle() {
            return;
        }
        if !self.words[self.idx].is_started() {
            self.step_back();
        }
        self.words[self.idx].clear();
    }

    /// Records speed samples. Call it regularly while the test runs.
    pub fn tick(&mut self) {
        if self.settle() || !self.is_started() {
            return;
        }
        let (elapsed, counts) = (self.elapsed_ms(), self.counts());
        self.sampler.tick(elapsed, counts);
    }

    /// Ends the test and freezes its clock. Safe to call more than once.
    pub fn finish(&mut self) {
        if self.is_finished() {
            return;
        }
        let now = self.clock.now_ms();
        let start = *self.start_ms.get_or_insert(now);
        self.end_ms = Some(
            self.rules
                .time_limit_ms
                .map_or(now, |limit| now.min(start + limit)),
        );
        let (elapsed, counts) = (self.elapsed_ms(), self.counts());
        self.sampler.finish(elapsed, counts);
    }

    /// The numbers for the test so far; final once the test is finished.
    pub fn stats(&self) -> TestStats {
        let counts = self.counts();
        let elapsed = self.elapsed_ms();
        let samples = self.sampler.samples().to_vec();
        let raw_series: Vec<f64> = samples.iter().map(|s| s.raw).collect();
        TestStats {
            duration_ms: elapsed,
            wpm: scoring::words_per_minute(counts.good as f64, elapsed),
            raw_wpm: scoring::words_per_minute(counts.raw as f64, elapsed),
            accuracy: scoring::accuracy(self.correct_keys, self.keystrokes),
            consistency: scoring::consistency(&raw_series),
            chars: scoring::char_breakdown(&self.words, self.idx, self.rules.freeform),
            samples,
        }
    }

    /// Finishes a timed test whose limit has passed. Returns whether the
    /// test is over, in which case the caller should ignore the command.
    fn settle(&mut self) -> bool {
        if self.is_expired() {
            self.finish();
        }
        self.is_finished()
    }

    fn begin(&mut self) {
        if self.start_ms.is_none() {
            self.start_ms = Some(self.clock.now_ms());
        }
    }

    fn is_last_word(&self) -> bool {
        self.idx + 1 == self.words.len()
    }

    /// Moves back one word if the previous word may be edited.
    fn step_back(&mut self) -> bool {
        let Some(previous) = self.idx.checked_sub(1).map(|i| &self.words[i]) else {
            return false;
        };
        if !self.rules.freeform && previous.is_correct() {
            return false;
        }
        self.idx -= 1;
        true
    }

    fn refill(&mut self) {
        if self.words.len() - self.idx <= REFILL_THRESHOLD {
            let more = self.source.more();
            self.append(more);
        }
    }

    fn append(&mut self, targets: Vec<String>) {
        self.words.extend(targets.iter().map(|t| Word::new(t)));
    }

    fn counts(&self) -> CreditedChars {
        scoring::credited_chars(&self.words, self.idx, self.rules.freeform)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::clock::ManualClock;
    use crate::core::random::Mulberry32;
    use crate::core::settings::{Mode, TestSettings};
    use crate::core::text::generator::GeneratorOptions;
    use crate::core::text::sources::{EmptySource, FixedSource, RandomWordSource};

    fn rules(mode: Mode, seconds: u32) -> ModeRules {
        ModeRules::for_settings(&TestSettings {
            mode,
            seconds,
            ..TestSettings::default()
        })
    }

    fn fixed_in(mode: Mode, words: &[&str]) -> (TypingTest, ManualClock) {
        let clock = ManualClock::new();
        let test = TypingTest::new(
            rules(mode, 30),
            Box::new(FixedSource::new(words.iter().copied())),
            Rc::new(clock.clone()),
        );
        (test, clock)
    }

    fn fixed(words: &[&str]) -> (TypingTest, ManualClock) {
        fixed_in(Mode::Words, words)
    }

    fn timed(seconds: u32) -> (TypingTest, ManualClock) {
        let clock = ManualClock::new();
        let pool = ["aa", "bb", "cc"].iter().map(|s| (*s).to_owned()).collect();
        let source = RandomWordSource::new(
            pool,
            GeneratorOptions::default(),
            Box::new(Mulberry32::new(1)),
            None,
        )
        .with_batch(30);
        let test = TypingTest::new(
            rules(Mode::Time, seconds),
            Box::new(source),
            Rc::new(clock.clone()),
        );
        (test, clock)
    }

    fn zen() -> (TypingTest, ManualClock) {
        let clock = ManualClock::new();
        let test = TypingTest::new(
            rules(Mode::Zen, 30),
            Box::new(EmptySource),
            Rc::new(clock.clone()),
        );
        (test, clock)
    }

    fn type_text(test: &mut TypingTest, text: &str) {
        text.chars().for_each(|c| test.type_char(c));
    }

    fn typed(test: &TypingTest, i: usize) -> String {
        test.words()[i].typed_string()
    }

    fn current_target(test: &TypingTest) -> String {
        test.words()[test.index()].target_string()
    }

    // Scoring

    #[test]
    fn scores_a_perfect_run_cleanly() {
        let (mut test, clock) = fixed(&["the", "quick", "brown"]);
        type_text(&mut test, "the quick brow");
        clock.advance(60_000.0);
        test.type_char('n');

        assert!(test.is_finished());
        let stats = test.stats();
        // 15 characters including the two spaces is 3 words, in one minute.
        assert!((stats.wpm - 3.0).abs() < 1e-9);
        assert!((stats.raw_wpm - 3.0).abs() < 1e-9);
        assert_eq!(stats.accuracy, 100.0);
        assert_eq!(
            stats.chars,
            CharBreakdown {
                correct: 15,
                incorrect: 0,
                extra: 0,
                missed: 0
            }
        );
        assert_eq!(stats.duration_ms, 60_000.0);
    }

    #[test]
    fn a_correction_does_not_erase_the_mistake_from_accuracy() {
        let (mut test, _) = fixed(&["cat", "dog"]);
        type_text(&mut test, "cx");
        test.backspace();
        type_text(&mut test, "at dog");
        // c x a t space d o g: 8 keystrokes, 1 wrong.
        assert_eq!(test.stats().accuracy, 87.5);
        assert_eq!(test.stats().chars.incorrect, 0);
    }

    #[test]
    fn a_word_left_with_a_mistake_earns_no_net_speed() {
        let (mut test, clock) = fixed(&["aaaa", "bbbb", "cccc"]);
        type_text(&mut test, "aaax bbbb ccc");
        clock.advance(60_000.0);
        test.type_char('c');
        let stats = test.stats();
        assert!((stats.wpm - 9.0 / 5.0).abs() < 1e-9);
        assert!((stats.raw_wpm - 14.0 / 5.0).abs() < 1e-9);
    }

    #[test]
    fn counts_characters_skipped_with_an_early_space_as_missed() {
        let (mut test, _) = fixed(&["hello", "world"]);
        type_text(&mut test, "he wor");
        assert_eq!(test.stats().chars.missed, 3);
    }

    #[test]
    fn caps_characters_typed_past_the_end_of_a_word() {
        let (mut test, _) = fixed(&["ab", "cd"]);
        type_text(&mut test, &format!("ab{}", "z".repeat(MAX_EXTRA_CHARS + 5)));
        assert_eq!(
            typed(&test, 0),
            format!("ab{}", "z".repeat(MAX_EXTRA_CHARS))
        );
    }

    // Navigation

    #[test]
    fn ignores_a_space_before_a_word_is_started() {
        let (mut test, _) = fixed(&["one", "two"]);
        test.type_char(' ');
        assert_eq!(test.index(), 0);
        assert!(!test.is_started());
    }

    #[test]
    fn will_not_backspace_into_a_correctly_typed_word() {
        let (mut test, _) = fixed(&["one", "two"]);
        type_text(&mut test, "one ");
        test.backspace();
        assert_eq!(test.index(), 1);
        assert_eq!(typed(&test, 0), "one");
    }

    #[test]
    fn backspaces_into_a_mistyped_word_deleting_its_last_character() {
        let (mut test, _) = fixed(&["one", "two"]);
        type_text(&mut test, "onx ");
        test.backspace();
        assert_eq!(test.index(), 0);
        assert_eq!(typed(&test, 0), "on");
    }

    #[test]
    fn deletes_a_word_then_steps_back_into_a_mistyped_one() {
        let (mut test, _) = fixed(&["one", "two", "six"]);
        type_text(&mut test, "onx tw");
        test.delete_word();
        assert_eq!(typed(&test, 1), "");
        assert_eq!(test.index(), 1);
        test.delete_word();
        assert_eq!(test.index(), 0);
        assert_eq!(typed(&test, 0), "");
    }

    #[test]
    fn keeps_a_correct_previous_word_when_deleting_from_an_empty_word() {
        let (mut test, _) = fixed(&["one", "two"]);
        type_text(&mut test, "one ");
        test.delete_word();
        assert_eq!(test.index(), 1);
        assert_eq!(typed(&test, 0), "one");
    }

    #[test]
    fn backspace_at_the_very_start_does_nothing() {
        let (mut test, _) = fixed(&["one"]);
        test.backspace();
        test.delete_word();
        assert_eq!(test.index(), 0);
        assert!(!test.is_started());
    }

    // Finite modes

    #[test]
    fn ends_on_the_last_character_of_the_last_word() {
        let (mut test, _) = fixed_in(Mode::Quote, &["hi", "yo"]);
        type_text(&mut test, "hi y");
        assert!(!test.is_finished());
        test.type_char('o');
        assert!(test.is_finished());
    }

    #[test]
    fn ends_on_a_space_after_a_mistyped_last_word() {
        let (mut test, _) = fixed(&["hi", "yo"]);
        type_text(&mut test, "hi ya");
        assert!(!test.is_finished());
        test.type_char(' ');
        assert!(test.is_finished());
        assert_eq!(test.index(), 1);
    }

    #[test]
    fn reports_progress_through_the_words() {
        let (mut test, _) = fixed(&["a", "b", "c", "d"]);
        assert_eq!(test.progress(), 0.0);
        type_text(&mut test, "a b ");
        assert_eq!(test.progress(), 0.5);
        assert_eq!(test.remaining_ms(), None);
    }

    #[test]
    fn ignores_input_once_finished() {
        let (mut test, _) = fixed(&["go"]);
        type_text(&mut test, "go");
        test.type_char('x');
        test.backspace();
        test.delete_word();
        test.space();
        assert_eq!(typed(&test, 0), "go");
    }

    #[test]
    fn has_a_placeholder_word_when_given_no_text() {
        let (test, _) = fixed(&[]);
        assert_eq!(test.words().len(), 1);
        assert_eq!(test.targets(), [""]);
    }

    // Timed mode

    #[test]
    fn counts_down_from_the_limit_once_started() {
        let (mut test, clock) = timed(15);
        assert_eq!(test.remaining_ms(), Some(15_000.0));
        clock.advance(5_000.0);
        assert_eq!(test.remaining_ms(), Some(15_000.0));
        test.type_char('a');
        clock.advance(4_000.0);
        assert_eq!(test.remaining_ms(), Some(11_000.0));
        assert!((test.progress() - 4.0 / 15.0).abs() < 1e-9);
    }

    #[test]
    fn keeps_generating_words_ahead_of_the_cursor() {
        let (mut test, _) = timed(15);
        assert_eq!(test.words().len(), 30);
        for _ in 0..12 {
            let target = current_target(&test);
            type_text(&mut test, &format!("{target} "));
        }
        assert!(test.words().len() - test.index() > REFILL_THRESHOLD);
    }

    #[test]
    fn expires_at_the_limit_and_caps_its_duration_there() {
        let (mut test, clock) = timed(15);
        test.type_char('a');
        clock.advance(15_400.0);
        assert!(test.is_expired());
        test.type_char('a');
        assert!(test.is_finished());
        assert_eq!(test.stats().duration_ms, 15_000.0);
        assert_eq!(typed(&test, 0), "a");
    }

    #[test]
    fn finishes_from_a_tick_after_the_limit() {
        let (mut test, clock) = timed(15);
        test.type_char('a');
        clock.advance(20_000.0);
        test.tick();
        assert!(test.is_finished());
        assert_eq!(test.elapsed_ms(), 15_000.0);
    }

    #[test]
    fn samples_speed_each_second() {
        let (mut test, clock) = timed(15);
        for _ in 0..3 {
            let target = current_target(&test);
            type_text(&mut test, &format!("{target} "));
            clock.advance(1_000.0);
            test.tick();
        }
        let stats = test.stats();
        let seconds: Vec<f64> = stats.samples.iter().map(|s| s.second).collect();
        assert_eq!(seconds, [1.0, 2.0, 3.0]);
        assert!(stats.samples.iter().all(|s| s.wpm == 36.0));
        assert_eq!(stats.consistency, 100.0);
    }

    #[test]
    fn does_not_sample_before_it_starts() {
        let (mut test, clock) = timed(15);
        clock.advance(3_000.0);
        test.tick();
        assert!(test.stats().samples.is_empty());
        assert_eq!(test.live_wpm(), 0.0);
    }

    // Free typing

    #[test]
    fn free_typing_accepts_anything_and_scores_it_as_correct() {
        let (mut test, clock) = zen();
        type_text(&mut test, "anything goes ");
        clock.advance(60_000.0);
        test.finish();
        let stats = test.stats();
        assert!(test.is_freeform());
        assert_eq!(stats.accuracy, 100.0);
        assert!((stats.wpm - 14.0 / 5.0).abs() < 1e-9);
        assert_eq!(test.index(), 2);
        assert_eq!(test.progress(), 0.0);
    }

    #[test]
    fn free_typing_lets_backspace_move_between_words() {
        let (mut test, _) = zen();
        type_text(&mut test, "ab cd ");
        test.backspace();
        assert_eq!(test.index(), 1);
        assert_eq!(typed(&test, 1), "c");
    }

    #[test]
    fn free_typing_only_ends_when_told_to() {
        let (mut test, clock) = zen();
        type_text(&mut test, "abc ");
        clock.advance(600_000.0);
        test.tick();
        assert!(!test.is_finished());
        test.finish();
        test.finish();
        assert!(test.is_finished());
        assert_eq!(test.elapsed_ms(), 600_000.0);
    }

    #[test]
    fn finishing_before_starting_yields_an_empty_result() {
        let (mut test, _) = zen();
        test.finish();
        let stats = test.stats();
        assert_eq!(stats.duration_ms, 0.0);
        assert_eq!(stats.wpm, 0.0);
        assert_eq!(stats.accuracy, 0.0);
    }

    #[test]
    fn finishes_when_an_endless_source_runs_dry() {
        let clock = ManualClock::new();
        let mut test = TypingTest::new(
            rules(Mode::Time, 30),
            Box::new(FixedSource::new(["one"])),
            Rc::new(clock),
        );
        type_text(&mut test, "one ");
        assert!(test.is_finished());
    }
}
