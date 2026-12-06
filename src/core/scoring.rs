//! Pure scoring functions: credited characters, breakdown, speed,
//! consistency and accuracy.

use super::word::Word;

/// Characters in a standard "word" for words-per-minute purposes.
pub const CHARS_PER_WORD: f64 = 5.0;

/// Characters credited towards net and raw speed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CreditedChars {
    /// Characters of correctly typed words, plus the space after each.
    pub good: usize,
    /// Everything typed, mistakes included, plus each word-ending space.
    pub raw: usize,
}

/// The typed text broken down the way the results screen reports it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CharBreakdown {
    pub correct: usize,
    pub incorrect: usize,
    /// Typed past the end of a word.
    pub extra: usize,
    /// Skipped by pressing space before a word was finished.
    pub missed: usize,
}

/// Counts the characters that earn speed. A word contributes to `good` only
/// when it is exactly right, so a word with a mistake left in it earns
/// nothing. Words before `index` have been committed with a space, which
/// counts too.
pub fn credited_chars(words: &[Word], index: usize, freeform: bool) -> CreditedChars {
    words
        .iter()
        .enumerate()
        .fold(CreditedChars::default(), |acc, (i, w)| {
            let committed = usize::from(i < index);
            let good = if freeform {
                w.typed().len() + committed
            } else if w.is_correct() {
                w.target().len() + committed
            } else {
                0
            };
            CreditedChars {
                good: acc.good + good,
                raw: acc.raw + w.typed().len() + committed,
            }
        })
}

/// Classifies every typed character. The space that committed a word counts
/// as correct only when the word it closed was correct, matching how
/// accuracy treats it.
pub fn char_breakdown(words: &[Word], index: usize, freeform: bool) -> CharBreakdown {
    let mut b = CharBreakdown::default();
    for (i, w) in words.iter().enumerate() {
        let committed = i < index;
        if freeform {
            b.correct += w.typed().len() + usize::from(committed);
            continue;
        }
        for (typed, target) in w.typed().iter().zip(w.target()) {
            if typed == target {
                b.correct += 1;
            } else {
                b.incorrect += 1;
            }
        }
        b.extra += w.extra().len();
        if committed {
            b.missed += w.target().len().saturating_sub(w.typed().len());
            if w.is_correct() {
                b.correct += 1;
            } else {
                b.incorrect += 1;
            }
        }
    }
    b
}

/// Converts a character count over a duration into words per minute.
pub fn words_per_minute(chars: f64, elapsed_ms: f64) -> f64 {
    if elapsed_ms <= 0.0 {
        return 0.0;
    }
    chars / CHARS_PER_WORD / (elapsed_ms / 60_000.0)
}

/// Scores how even a series of speeds is, as 100 minus the coefficient of
/// variation (as a percentage), clamped to 0..=100. Metronomic typing scores
/// high; bursts and stalls score low. Fewer than two samples score 0.
pub fn consistency(values: &[f64]) -> f64 {
    if values.len() < 2 {
        return 0.0;
    }
    let n = values.len() as f64;
    let mean = values.iter().sum::<f64>() / n;
    if mean <= 0.0 {
        return 0.0;
    }
    let variance = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / n;
    let cv = variance.sqrt() / mean;
    ((1.0 - cv) * 100.0).clamp(0.0, 100.0)
}

/// Keystroke accuracy as a percentage; 0 when nothing was pressed.
pub fn accuracy(correct_keys: u32, keystrokes: u32) -> f64 {
    if keystrokes == 0 {
        0.0
    } else {
        f64::from(correct_keys) / f64::from(keystrokes) * 100.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(pairs: &[(&str, &str)]) -> Vec<Word> {
        pairs
            .iter()
            .map(|(target, typed)| {
                let mut w = Word::new(target);
                typed.chars().for_each(|c| w.push(c));
                w
            })
            .collect()
    }

    #[test]
    fn credits_only_correct_words_towards_good() {
        let ws = words(&[("the", "the"), ("cat", "cax"), ("sat", "sa")]);
        let c = credited_chars(&ws, 2, false);
        // "the" + space = 4 good; raw = 3+1 + 3+1 + 2.
        assert_eq!(c, CreditedChars { good: 4, raw: 10 });
    }

    #[test]
    fn credits_everything_when_freeform() {
        let ws = words(&[("", "abc"), ("", "de")]);
        assert_eq!(
            credited_chars(&ws, 1, true),
            CreditedChars { good: 6, raw: 6 }
        );
    }

    #[test]
    fn breaks_characters_down() {
        let ws = words(&[
            ("hello", "hexlo"),
            ("ab", "abcd"),
            ("world", "wo"),
            ("x", ""),
        ]);
        let b = char_breakdown(&ws, 3, false);
        assert_eq!(
            b,
            CharBreakdown {
                // h e l o + a b + w o; no committing space was correct.
                correct: 8,
                // x, plus three wrong committing spaces.
                incorrect: 4,
                extra: 2,
                missed: 3,
            }
        );
    }

    #[test]
    fn breakdown_counts_freeform_as_correct() {
        let ws = words(&[("", "ab"), ("", "c")]);
        assert_eq!(char_breakdown(&ws, 1, true).correct, 4);
    }

    #[test]
    fn converts_characters_to_wpm() {
        assert_eq!(words_per_minute(50.0, 60_000.0), 10.0);
        assert_eq!(words_per_minute(25.0, 30_000.0), 10.0);
        assert_eq!(words_per_minute(10.0, 0.0), 0.0);
    }

    #[test]
    fn scores_consistency() {
        assert_eq!(consistency(&[50.0, 50.0, 50.0]), 100.0);
        assert_eq!(consistency(&[50.0]), 0.0);
        assert_eq!(consistency(&[0.0, 0.0]), 0.0);
        let c = consistency(&[40.0, 60.0]);
        assert!((c - 80.0).abs() < 1e-9, "{c}");
        assert_eq!(consistency(&[0.0, 100.0, 0.0, 0.0, 0.0]), 0.0);
    }

    #[test]
    fn computes_accuracy() {
        assert_eq!(accuracy(0, 0), 0.0);
        assert_eq!(accuracy(7, 8), 87.5);
    }
}
