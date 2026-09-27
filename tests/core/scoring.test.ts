import { describe, expect, it } from 'vitest';
import {
  accuracy,
  charBreakdown,
  consistency,
  creditedChars,
  wordsPerMinute,
} from '../../src/core/scoring';
import { Word } from '../../src/core/word';

const words = (...pairs: [string, string][]) => pairs.map(([t, typed]) => new Word(t, typed));

describe('creditedChars', () => {
  it('credits correct words and the spaces that committed them', () => {
    const list = words(['the', 'the'], ['cat', 'cat'], ['sat', 'sa']);
    expect(creditedChars(list, 2, false)).toEqual({ good: 8, raw: 10 });
  });

  it('gives a word with a mistake nothing towards net speed', () => {
    const list = words(['the', 'tha'], ['cat', 'c']);
    expect(creditedChars(list, 1, false)).toEqual({ good: 0, raw: 5 });
  });

  it('credits the final word once it is complete, without a space', () => {
    expect(creditedChars(words(['go', 'go']), 0, false)).toEqual({ good: 2, raw: 2 });
  });

  it('credits everything typed in free typing', () => {
    expect(creditedChars(words(['', 'abc'], ['', 'de']), 1, true)).toEqual({ good: 6, raw: 6 });
  });
});

describe('charBreakdown', () => {
  it('classifies correct, incorrect, extra and missed characters', () => {
    const list = words(['cat', 'cxt'], ['dog', 'dogs'], ['bird', 'bi'], ['fish', 'f']);
    expect(charBreakdown(list, 3, false)).toEqual({
      // c,t + d,o,g + b,i + f
      correct: 8,
      // x + the three spaces after wrong words
      incorrect: 4,
      extra: 1,
      // "rd" from bird; fish is still being typed
      missed: 2,
    });
  });

  it('counts the space after a correct word as correct', () => {
    expect(charBreakdown(words(['a', 'a'], ['b', '']), 1, false)).toMatchObject({
      correct: 2,
      incorrect: 0,
    });
  });

  it('counts everything as correct in free typing', () => {
    expect(charBreakdown(words(['', 'hey'], ['', 'yo']), 1, true)).toEqual({
      correct: 6,
      incorrect: 0,
      extra: 0,
      missed: 0,
    });
  });
});

describe('wordsPerMinute', () => {
  it('uses five characters per word', () => {
    expect(wordsPerMinute(50, 60_000)).toBe(10);
    expect(wordsPerMinute(25, 15_000)).toBe(20);
  });

  it('is zero before any time has passed', () => {
    expect(wordsPerMinute(10, 0)).toBe(0);
  });
});

describe('consistency', () => {
  it('is 100 for a perfectly even pace', () => {
    expect(consistency([60, 60, 60])).toBe(100);
  });

  it('drops as the pace varies', () => {
    expect(consistency([50, 70])).toBeCloseTo(100 - (10 / 60) * 100);
  });

  it('stays within 0..100', () => {
    expect(consistency([0, 0, 0, 300])).toBe(0);
  });

  it('is zero without enough data', () => {
    expect(consistency([])).toBe(0);
    expect(consistency([80])).toBe(0);
    expect(consistency([0, 0])).toBe(0);
  });
});

describe('accuracy', () => {
  it('is the share of correct keystrokes', () => {
    expect(accuracy(9, 10)).toBe(90);
    expect(accuracy(0, 0)).toBe(0);
  });
});
