import { describe, expect, it } from 'vitest';
import { seededRandom } from '../../../src/core/random';
import {
  applyNumbers,
  applyPunctuation,
  capitalize,
  generateWords,
  parseWordList,
} from '../../../src/core/text/generator';

const plain = { punctuation: false, numbers: false };
const POOL = ['apple', 'banana', 'cherry', 'date'];

/** A generator that replays a fixed sequence. */
const sequence = (...values: number[]) => {
  let i = 0;
  return () => values[i++ % values.length] ?? 0;
};

describe('parseWordList', () => {
  it('splits lines and drops blanks', () => {
    expect(parseWordList('one\r\n two \n\n three\n')).toEqual(['one', 'two', 'three']);
  });
});

describe('generateWords', () => {
  it('draws the requested number of words from the pool', () => {
    const words = generateWords(POOL, 50, plain, seededRandom(1));
    expect(words).toHaveLength(50);
    expect(words.every((w) => POOL.includes(w))).toBe(true);
  });

  it('never repeats a word back to back', () => {
    const words = generateWords(['x', 'y'], 200, plain, seededRandom(9));
    for (let i = 1; i < words.length; i++) expect(words[i]).not.toBe(words[i - 1]);
  });

  it('tolerates a single-word pool', () => {
    expect(generateWords(['solo'], 3, plain, seededRandom(1))).toEqual(['solo', 'solo', 'solo']);
  });

  it('returns nothing for a non-positive count', () => {
    expect(generateWords(POOL, 0, plain, seededRandom(1))).toEqual([]);
  });

  it('rejects an empty pool', () => {
    expect(() => generateWords([], 1, plain, seededRandom(1))).toThrow(RangeError);
  });

  it('is reproducible from a seed', () => {
    const opts = { punctuation: true, numbers: true };
    expect(generateWords(POOL, 30, opts, seededRandom(5))).toEqual(
      generateWords(POOL, 30, opts, seededRandom(5)),
    );
  });

  it('adds numbers and punctuation when asked', () => {
    const words = generateWords(POOL, 400, { punctuation: true, numbers: true }, seededRandom(2));
    expect(words.some((w) => /^\d+$/.test(w))).toBe(true);
    expect(words.some((w) => /[.,;:!?]$/.test(w))).toBe(true);
    expect(words.some((w) => /^[A-Z]/.test(w))).toBe(true);
  });
});

describe('applyNumbers', () => {
  it('replaces a word when the roll is under one in ten', () => {
    const words = ['a', 'b'];
    // word a: roll 0.05 -> replace, 2 digits (0.3*4=1.2 -> 1+1), value 0.42*100 = 42
    // word b: roll 0.5 -> keep
    applyNumbers(words, sequence(0.05, 0.3, 0.42, 0.5));
    expect(words).toEqual(['42', 'b']);
  });
});

describe('applyPunctuation', () => {
  const cases: [number, string][] = [
    [0.01, '"Word"'],
    [0.05, '(Word)'],
    [0.08, "Word's"],
    [0.12, 'Word,'],
    [0.15, 'Word;'],
    [0.18, 'Word:'],
    [0.2, 'Word-next'],
    [0.9, 'Word'],
  ];
  it.each(cases)('decorates a word for roll %f as %s', (roll, expected) => {
    const words = ['word', 'next', 'end'];
    applyPunctuation(words, sequence(roll, 0.9));
    expect(words[0]).toBe(expected);
  });

  it('ends a sentence and capitalises the next word', () => {
    const words = ['one', 'two', 'three'];
    // roll 0.25 ends the sentence; mark roll 0.95 -> '.'; next word roll 0.9 -> plain
    applyPunctuation(words, sequence(0.25, 0.95, 0.9));
    expect(words).toEqual(['One.', 'Two', 'three.']);
  });

  it.each([
    [0.05, '!'],
    [0.15, '?'],
  ])('uses %f to pick the sentence mark %s', (markRoll, mark) => {
    const words = ['one', 'two'];
    applyPunctuation(words, sequence(0.25, markRoll));
    expect(words[0]).toBe(`One${mark}`);
  });

  it('leaves numbers alone and always ends with a full stop', () => {
    const words = ['12', 'go'];
    applyPunctuation(words, sequence(0.01));
    expect(words).toEqual(['12', 'go.']);
  });

  it('keeps an existing final mark', () => {
    const words = ['stop!'];
    applyPunctuation(words, sequence(0.9));
    expect(words).toEqual(['Stop!']);
  });

  it('does nothing to an empty list', () => {
    const words: string[] = [];
    applyPunctuation(words, sequence(0));
    expect(words).toEqual([]);
  });
});

describe('capitalize', () => {
  it('upper-cases the first letter, skipping leading symbols', () => {
    expect(capitalize('hello')).toBe('Hello');
    expect(capitalize('"quoted"')).toBe('"Quoted"');
    expect(capitalize('123')).toBe('123');
  });
});
