import type { ReadonlyWord } from './word';

/** Characters in a standard "word" for words-per-minute purposes. */
export const CHARS_PER_WORD = 5;

/** Characters credited towards net and raw speed. */
export interface CreditedChars {
  /** Characters of correctly typed words, plus the space after each. */
  readonly good: number;
  /** Everything typed, mistakes included, plus each word-ending space. */
  readonly raw: number;
}

/** The typed text broken down the way the results screen reports it. */
export interface CharBreakdown {
  readonly correct: number;
  readonly incorrect: number;
  /** Typed past the end of a word. */
  readonly extra: number;
  /** Skipped by pressing space before a word was finished. */
  readonly missed: number;
}

/**
 * Counts the characters that earn speed. A word contributes to `good` only
 * when it is exactly right, so a word with a mistake left in it earns nothing.
 * Words before `index` have been committed with a space, which counts too.
 */
export function creditedChars(
  words: readonly ReadonlyWord[],
  index: number,
  freeform: boolean,
): CreditedChars {
  let good = 0;
  let raw = 0;
  words.forEach((w, i) => {
    const committed = i < index ? 1 : 0;
    raw += w.typed.length + committed;
    if (freeform) {
      good += w.typed.length + committed;
    } else if (w.isCorrect) {
      good += w.target.length + committed;
    }
  });
  return { good, raw };
}

/**
 * Classifies every typed character. The space that committed a word counts as
 * correct only when the word it closed was correct, matching how accuracy
 * treats it.
 */
export function charBreakdown(
  words: readonly ReadonlyWord[],
  index: number,
  freeform: boolean,
): CharBreakdown {
  let correct = 0;
  let incorrect = 0;
  let extra = 0;
  let missed = 0;

  words.forEach((w, i) => {
    const committed = i < index;
    if (freeform) {
      correct += w.typed.length + (committed ? 1 : 0);
      return;
    }
    const overlap = Math.min(w.typed.length, w.target.length);
    for (let j = 0; j < overlap; j++) {
      if (w.typed[j] === w.target[j]) correct++;
      else incorrect++;
    }
    extra += w.extra.length;
    if (committed) {
      missed += Math.max(0, w.target.length - w.typed.length);
      if (w.isCorrect) correct++;
      else incorrect++;
    }
  });

  return { correct, incorrect, extra, missed };
}

/** Converts a character count over a duration into words per minute. */
export function wordsPerMinute(chars: number, elapsedMs: number): number {
  if (elapsedMs <= 0) return 0;
  return chars / CHARS_PER_WORD / (elapsedMs / 60_000);
}

/**
 * Scores how even a series of speeds is, as 100 minus the coefficient of
 * variation (as a percentage), clamped to 0..100. Metronomic typing scores
 * high; bursts and stalls score low. Fewer than two samples score 0.
 */
export function consistency(values: readonly number[]): number {
  if (values.length < 2) return 0;
  const mean = values.reduce((a, b) => a + b, 0) / values.length;
  if (mean <= 0) return 0;
  const variance = values.reduce((acc, v) => acc + (v - mean) ** 2, 0) / values.length;
  const cv = Math.sqrt(variance) / mean;
  return Math.min(100, Math.max(0, (1 - cv) * 100));
}

/** Keystroke accuracy as a percentage; 0 when nothing was pressed. */
export function accuracy(correctKeys: number, keystrokes: number): number {
  return keystrokes > 0 ? (correctKeys / keystrokes) * 100 : 0;
}
