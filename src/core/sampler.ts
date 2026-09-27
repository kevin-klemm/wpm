import { wordsPerMinute, type CreditedChars } from './scoring';

/** Speed over one slice of a test, for the results graph. */
export interface SpeedSample {
  /** End of the slice, in seconds from the start of the test. */
  readonly second: number;
  readonly wpm: number;
  readonly raw: number;
  /** Mistyped keys during the slice. */
  readonly errors: number;
}

/**
 * A trailing partial second shorter than this is folded into the previous
 * sample rather than plotted, since a rate over a sliver of time is noise.
 */
export const MIN_PARTIAL_MS = 500;

/**
 * Turns running character totals into per-second speed samples.
 *
 * The owner calls {@link tick} often (every animation frame is fine); a sample
 * is recorded for each whole second that has passed, so a stalled timer
 * leaves no gaps. {@link finish} records the trailing partial second.
 */
export class SpeedSampler {
  private readonly recorded: SpeedSample[] = [];
  private lastMs = 0;
  private lastGood = 0;
  private lastRaw = 0;
  private pendingErrors = 0;

  get samples(): readonly SpeedSample[] {
    return this.recorded;
  }

  noteError(): void {
    this.pendingErrors++;
  }

  tick(elapsedMs: number, counts: CreditedChars): void {
    const wholeMs = Math.floor(elapsedMs / 1000) * 1000;
    if (wholeMs > this.lastMs) this.record(wholeMs, counts);
  }

  finish(elapsedMs: number, counts: CreditedChars): void {
    this.tick(elapsedMs, counts);
    const span = elapsedMs - this.lastMs;
    if (span >= MIN_PARTIAL_MS || (this.recorded.length === 0 && span > 0)) {
      this.record(elapsedMs, counts);
      return;
    }
    const last = this.recorded.pop();
    if (last) this.recorded.push({ ...last, errors: last.errors + this.pendingErrors });
    this.pendingErrors = 0;
  }

  /**
   * Records samples up to `untilMs`. When more than a second has passed since
   * the last sample, the characters typed in between are spread evenly over
   * each missed second, and the errors are attributed to the final one.
   */
  private record(untilMs: number, counts: CreditedChars): void {
    const span = untilMs - this.lastMs;
    const wpm = Math.max(0, wordsPerMinute(counts.good - this.lastGood, span));
    const raw = Math.max(0, wordsPerMinute(counts.raw - this.lastRaw, span));

    for (let t = this.lastMs + 1000; t < untilMs; t += 1000) {
      this.recorded.push({ second: t / 1000, wpm, raw, errors: 0 });
    }
    this.recorded.push({ second: untilMs / 1000, wpm, raw, errors: this.pendingErrors });

    this.lastMs = untilMs;
    this.lastGood = counts.good;
    this.lastRaw = counts.raw;
    this.pendingErrors = 0;
  }
}
