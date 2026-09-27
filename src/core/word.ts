/**
 * One target word and whatever has been typed against it.
 *
 * Words are mutated in place by the typing engine; everything else should
 * treat them as read-only through {@link ReadonlyWord}.
 */
export class Word {
  constructor(
    readonly target: string,
    public typed = '',
  ) {}

  /** Whether the word has been typed exactly. */
  get isCorrect(): boolean {
    return this.typed === this.target;
  }

  /** Whether any character has been typed for this word. */
  get isStarted(): boolean {
    return this.typed.length > 0;
  }

  /**
   * Whether nothing typed so far is wrong. An unfinished word is still clean;
   * one with extra characters past its end is not.
   */
  get isClean(): boolean {
    return this.typed.length <= this.target.length && this.target.startsWith(this.typed);
  }

  /** Characters typed past the end of the target. */
  get extra(): string {
    return this.typed.slice(this.target.length);
  }
}

/** A word as seen by code that must not change it. */
export type ReadonlyWord = Readonly<Word>;
