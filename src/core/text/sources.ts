import type { Random } from '../random';
import { generateWords, type GeneratorOptions } from './generator';
import { splitWords, type Quote } from './quotes';

/**
 * Supplies the words of a test. The engine asks for an initial batch, then
 * for more whenever the cursor nears the end of what it has. A finite source
 * returns an empty array once it is exhausted.
 */
export interface TextSource {
  initial(): string[];
  more(): string[];
}

/** Random words from a pool: an endless stream, or a fixed number. */
export class RandomWordSource implements TextSource {
  private remaining: number;

  /**
   * @param total the number of words to supply, or `Infinity` for a stream.
   * @param batch how many words to generate per request.
   */
  constructor(
    private readonly pool: readonly string[],
    private readonly options: GeneratorOptions,
    private readonly rng: Random,
    total: number,
    private readonly batch = 50,
  ) {
    this.remaining = total;
  }

  /** A fixed-length test gets all of its words at once; a stream gets one batch. */
  initial(): string[] {
    return this.take(Number.isFinite(this.remaining) ? this.remaining : this.batch);
  }

  more(): string[] {
    return this.take(this.batch);
  }

  private take(wanted: number): string[] {
    const n = Math.min(wanted, this.remaining);
    this.remaining -= n;
    return generateWords(this.pool, n, this.options, this.rng);
  }
}

/** The words of a single passage. */
export class QuoteSource implements TextSource {
  constructor(readonly quote: Quote) {}

  initial(): string[] {
    return splitWords(this.quote.text);
  }

  more(): string[] {
    return [];
  }
}

/** No target text at all, for free typing. */
export class EmptySource implements TextSource {
  initial(): string[] {
    return [];
  }

  more(): string[] {
    return [];
  }
}

/**
 * Replays a fixed list of words first, then continues from another source.
 * Used to repeat a test over exactly the same text; a timed test that runs
 * past the replayed words carries on with fresh ones.
 */
export class ReplaySource implements TextSource {
  constructor(
    private readonly words: readonly string[],
    private readonly next: TextSource,
  ) {}

  initial(): string[] {
    return [...this.words];
  }

  more(): string[] {
    return this.next.more();
  }
}
