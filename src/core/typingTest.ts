import type { Clock } from './clock';
import type { ModeRules } from './rules';
import { SpeedSampler, type SpeedSample } from './sampler';
import {
  accuracy,
  charBreakdown,
  consistency,
  creditedChars,
  wordsPerMinute,
  type CharBreakdown,
  type CreditedChars,
} from './scoring';
import type { TextSource } from './text/sources';
import { Word, type ReadonlyWord } from './word';

/**
 * How many characters may be typed past the end of a word, so a stuck key
 * cannot push the rest of the line out of view.
 */
export const MAX_EXTRA_CHARS = 10;

/** Fetch more words once the cursor is this close to the end of the buffer. */
export const REFILL_THRESHOLD = 20;

/** The final numbers for a test. */
export interface TestStats {
  readonly durationMs: number;
  /** Net speed: correctly typed words only. */
  readonly wpm: number;
  /** Gross speed: everything typed. */
  readonly rawWpm: number;
  /** Correct keystrokes as a percentage of all keystrokes. */
  readonly accuracy: number;
  /** How even the per-second raw speed was, 0..100. */
  readonly consistency: number;
  readonly chars: CharBreakdown;
  readonly samples: readonly SpeedSample[];
}

/**
 * A single typing test: the state machine that turns keystrokes into typed
 * text and typed text into speed. It knows nothing about the DOM; the UI
 * feeds it commands and reads its state back.
 *
 * The clock starts on the first keystroke. A timed test is over once its
 * limit passes, even if nobody calls {@link finish}: any later command
 * finishes it, and its duration is capped at the limit.
 */
export class TypingTest {
  private readonly words: Word[] = [];
  private idx = 0;
  private startMs: number | null = null;
  private endMs: number | null = null;

  // Keystroke tallies drive accuracy. They count what was pressed, not what
  // survives on screen, so correcting a typo does not erase it.
  private keystrokes = 0;
  private correctKeys = 0;

  private readonly sampler = new SpeedSampler();

  constructor(
    private readonly rules: ModeRules,
    private readonly source: TextSource,
    private readonly clock: Clock,
  ) {
    this.append(source.initial());
    if (this.words.length === 0) this.words.push(new Word(''));
  }

  /** The words so far, with what has been typed against each. */
  get wordList(): readonly ReadonlyWord[] {
    return this.words;
  }

  /** Position of the word being typed. */
  get index(): number {
    return this.idx;
  }

  get isStarted(): boolean {
    return this.startMs !== null;
  }

  get isFinished(): boolean {
    return this.endMs !== null;
  }

  /** Whether this is free typing with no target text. */
  get isFreeform(): boolean {
    return this.rules.freeform;
  }

  /** Time since the first keystroke, frozen once the test ends. */
  get elapsedMs(): number {
    if (this.startMs === null) return 0;
    const end = this.endMs ?? this.clock.now();
    const elapsed = end - this.startMs;
    const limit = this.rules.timeLimitMs;
    return limit === null ? elapsed : Math.min(elapsed, limit);
  }

  /** Time left in a timed test, or `null` for an untimed one. */
  get remainingMs(): number | null {
    const limit = this.rules.timeLimitMs;
    return limit === null ? null : Math.max(0, limit - this.elapsedMs);
  }

  /** How far through the test we are, from 0 to 1. Free typing stays at 0. */
  get progress(): number {
    const limit = this.rules.timeLimitMs;
    if (limit !== null) return this.elapsedMs / limit;
    if (this.rules.endsWithText) return this.idx / this.words.length;
    return 0;
  }

  /** Whether a running timed test has reached its limit. */
  get isExpired(): boolean {
    return !this.isFinished && this.isStarted && this.remainingMs === 0;
  }

  /** Current net speed, for the live display. */
  get liveWpm(): number {
    return wordsPerMinute(this.counts().good, this.elapsedMs);
  }

  /** Every target word, for repeating the test over the same text. */
  get targets(): string[] {
    return this.words.map((w) => w.target);
  }

  /** Applies one typed character. A space commits the current word. */
  type(char: string): void {
    if (this.settle()) return;
    if (char === ' ') {
      this.space();
      return;
    }
    this.begin();

    const word = this.current();
    if (this.rules.freeform) {
      word.typed += char;
      this.keystrokes++;
      this.correctKeys++;
      return;
    }
    if (word.typed.length >= word.target.length + MAX_EXTRA_CHARS) return;

    this.keystrokes++;
    if (word.target[word.typed.length] === char) this.correctKeys++;
    else this.sampler.noteError();
    word.typed += char;

    // A finite test ends on the last character of the last word rather than
    // waiting for a trailing space.
    if (this.rules.endsWithText && this.isLastWord() && word.isCorrect) this.finish();
  }

  /** Commits the current word and moves to the next. */
  space(): void {
    if (this.settle()) return;
    const word = this.current();
    // A space before anything has been typed is ignored, so a stray press at
    // the start of a word does not register as an error.
    if (!word.isStarted) return;
    this.begin();

    this.keystrokes++;
    if (word.isCorrect || this.rules.freeform) this.correctKeys++;
    else this.sampler.noteError();

    if (this.isLastWord()) {
      if (this.rules.endsWithText) {
        this.finish();
        return;
      }
      this.append(this.source.more());
      if (this.isLastWord()) {
        if (!this.rules.freeform) {
          this.finish();
          return;
        }
        this.words.push(new Word(''));
      }
    }
    this.idx++;
    this.refill();
  }

  /**
   * Deletes the last typed character. From the start of a word it steps back
   * into the previous word, but only if that word contains a mistake: a word
   * typed correctly stays committed.
   */
  backspace(): void {
    if (this.settle()) return;
    const word = this.current();
    if (!word.isStarted && this.stepBack()) {
      this.deleteLast(this.current());
      return;
    }
    this.deleteLast(word);
  }

  /** Clears the current word, or the previous one if the current is empty. */
  deleteWord(): void {
    if (this.settle()) return;
    if (!this.current().isStarted) this.stepBack();
    this.current().typed = '';
  }

  /** Records speed samples. Call it regularly while the test runs. */
  tick(): void {
    if (this.settle() || !this.isStarted) return;
    this.sampler.tick(this.elapsedMs, this.counts());
  }

  /** Ends the test and freezes its clock. Safe to call more than once. */
  finish(): void {
    if (this.isFinished) return;
    const now = this.clock.now();
    this.startMs ??= now;
    const limit = this.rules.timeLimitMs;
    this.endMs = limit === null ? now : Math.min(now, this.startMs + limit);
    this.sampler.finish(this.elapsedMs, this.counts());
  }

  /** The numbers for the test so far; final once the test is finished. */
  stats(): TestStats {
    const counts = this.counts();
    const elapsed = this.elapsedMs;
    const samples = this.sampler.samples;
    return {
      durationMs: elapsed,
      wpm: wordsPerMinute(counts.good, elapsed),
      rawWpm: wordsPerMinute(counts.raw, elapsed),
      accuracy: accuracy(this.correctKeys, this.keystrokes),
      consistency: consistency(samples.map((s) => s.raw)),
      chars: charBreakdown(this.words, this.idx, this.rules.freeform),
      samples,
    };
  }

  /**
   * Finishes a timed test whose limit has passed. Returns whether the test is
   * over, in which case the caller should ignore the command.
   */
  private settle(): boolean {
    if (this.isExpired) this.finish();
    return this.isFinished;
  }

  private begin(): void {
    this.startMs ??= this.clock.now();
  }

  private current(): Word {
    const word = this.words[this.idx];
    if (!word) throw new RangeError(`no word at index ${this.idx}`);
    return word;
  }

  private isLastWord(): boolean {
    return this.idx === this.words.length - 1;
  }

  private stepBack(): boolean {
    const previous = this.words[this.idx - 1];
    if (!previous || !(this.rules.freeform || !previous.isCorrect)) return false;
    this.idx--;
    return true;
  }

  private deleteLast(word: Word): void {
    word.typed = word.typed.slice(0, -1);
  }

  private refill(): void {
    if (this.words.length - this.idx <= REFILL_THRESHOLD) this.append(this.source.more());
  }

  private append(targets: readonly string[]): void {
    for (const t of targets) this.words.push(new Word(t));
  }

  private counts(): CreditedChars {
    return creditedChars(this.words, this.idx, this.rules.freeform);
  }
}
