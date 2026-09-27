import { describe, expect, it } from 'vitest';
import { Word } from '../../src/core/word';

describe('Word', () => {
  it('starts untyped', () => {
    const w = new Word('cat');
    expect(w.isStarted).toBe(false);
    expect(w.isClean).toBe(true);
    expect(w.isCorrect).toBe(false);
  });

  it('is clean while every typed letter matches', () => {
    expect(new Word('cat', 'ca').isClean).toBe(true);
    expect(new Word('cat', 'cu').isClean).toBe(false);
  });

  it('is correct only when typed exactly', () => {
    expect(new Word('cat', 'cat').isCorrect).toBe(true);
    expect(new Word('cat', 'cats').isCorrect).toBe(false);
  });

  it('reports characters typed past the end', () => {
    const w = new Word('cat', 'catss');
    expect(w.extra).toBe('ss');
    expect(w.isClean).toBe(false);
  });
});
