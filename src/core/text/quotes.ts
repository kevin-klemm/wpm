import type { QuoteLength } from '../settings';
import { pick, type Random } from '../random';

/** A fixed passage to type. */
export interface Quote {
  readonly text: string;
  readonly source: string;
}

/** Whether a passage of `chars` characters belongs in a length category. */
export function fitsLength(length: QuoteLength, chars: number): boolean {
  switch (length) {
    case 'short':
      return chars <= 100;
    case 'medium':
      return chars > 100 && chars <= 180;
    case 'long':
      return chars > 180;
    case 'all':
      return true;
  }
}

/**
 * Picks a quote in the requested length category, falling back to the whole
 * collection when the category is empty.
 */
export function pickQuote(quotes: readonly Quote[], length: QuoteLength, rng: Random): Quote {
  const pool = quotes.filter((q) => fitsLength(length, q.text.length));
  return pick(rng, pool.length > 0 ? pool : quotes);
}

/** Splits a passage into the words the engine consumes. */
export function splitWords(text: string): string[] {
  return text.split(/\s+/).filter((w) => w.length > 0);
}

/** Validates quote data loaded from JSON. */
export function parseQuotes(data: unknown): Quote[] {
  if (!Array.isArray(data)) throw new TypeError('quotes must be an array');
  return data.map((q: unknown, i) => {
    const item = q as Partial<Record<keyof Quote, unknown>> | null;
    if (typeof item?.text !== 'string' || item.text.trim() === '') {
      throw new TypeError(`quote ${i} has no text`);
    }
    return { text: item.text.trim(), source: typeof item.source === 'string' ? item.source : '' };
  });
}
