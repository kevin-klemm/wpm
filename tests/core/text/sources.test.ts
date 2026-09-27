import { describe, expect, it } from 'vitest';
import { seededRandom } from '../../../src/core/random';
import {
  EmptySource,
  QuoteSource,
  RandomWordSource,
  ReplaySource,
} from '../../../src/core/text/sources';

const plain = { punctuation: false, numbers: false };

describe('RandomWordSource', () => {
  it('supplies a fixed-length test all at once, then nothing', () => {
    const src = new RandomWordSource(['a', 'b'], plain, seededRandom(1), 120, 50);
    expect(src.initial()).toHaveLength(120);
    expect(src.more()).toEqual([]);
  });

  it('streams batches forever when unbounded', () => {
    const src = new RandomWordSource(['a', 'b'], plain, seededRandom(1), Infinity, 10);
    expect(src.initial()).toHaveLength(10);
    expect(src.more()).toHaveLength(10);
    expect(src.more()).toHaveLength(10);
  });
});

describe('QuoteSource', () => {
  it('supplies the passage once', () => {
    const src = new QuoteSource({ text: 'to be or not', source: '' });
    expect(src.initial()).toEqual(['to', 'be', 'or', 'not']);
    expect(src.more()).toEqual([]);
  });
});

describe('EmptySource', () => {
  it('supplies nothing', () => {
    const src = new EmptySource();
    expect(src.initial()).toEqual([]);
    expect(src.more()).toEqual([]);
  });
});

describe('ReplaySource', () => {
  it('replays its words, then defers to the next source', () => {
    const words = ['x', 'y'];
    const src = new ReplaySource(words, { initial: () => [], more: () => ['z'] });
    const first = src.initial();
    expect(first).toEqual(['x', 'y']);
    first.push('mutated');
    expect(src.initial()).toEqual(['x', 'y']);
    expect(src.more()).toEqual(['z']);
  });
});
