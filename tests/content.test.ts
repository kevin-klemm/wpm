import { describe, expect, it } from 'vitest';
import { BundledContent } from '../src/content';
import { LANGUAGES } from '../src/core/settings';

describe('BundledContent', () => {
  it('loads every language as a non-empty list of single words', () => {
    const content = new BundledContent();
    for (const language of LANGUAGES) {
      const words = content.words(language);
      expect(words.length).toBeGreaterThan(100);
      expect(words.every((w) => /^\S+$/.test(w))).toBe(true);
      expect(content.words(language)).toBe(words);
    }
  });

  it('loads quotes in every length band', () => {
    const quotes = new BundledContent().quotes();
    expect(quotes.some((q) => q.text.length <= 100)).toBe(true);
    expect(quotes.some((q) => q.text.length > 100 && q.text.length <= 180)).toBe(true);
    expect(quotes.some((q) => q.text.length > 180)).toBe(true);
  });
});
