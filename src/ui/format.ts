import type { TypingTest } from '../core/typingTest';

/** Rounds for display; speeds and percentages are shown as whole numbers. */
export function whole(n: number): string {
  return String(Math.round(n));
}

/** Formats a duration as seconds with one decimal, e.g. `29.8s`. */
export function seconds(ms: number): string {
  return `${(ms / 1000).toFixed(1)}s`;
}

/**
 * The counter shown above the text: seconds left in a timed test, words done
 * in a finite one, and elapsed seconds while free typing.
 */
export function counterText(test: TypingTest): string {
  const remaining = test.remainingMs;
  if (remaining !== null) return String(Math.ceil(remaining / 1000));
  if (test.isFreeform) return String(Math.floor(test.elapsedMs / 1000));
  return `${test.index}/${test.wordList.length}`;
}
