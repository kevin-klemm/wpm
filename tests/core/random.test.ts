import { describe, expect, it } from 'vitest';
import { pick, randomInt, seededRandom, systemRandom } from '../../src/core/random';

describe('seededRandom', () => {
  it('is deterministic for a seed', () => {
    const a = seededRandom(42);
    const b = seededRandom(42);
    const seqA = Array.from({ length: 5 }, a);
    expect(Array.from({ length: 5 }, b)).toEqual(seqA);
  });

  it('differs between seeds', () => {
    expect(seededRandom(1)()).not.toBe(seededRandom(2)());
  });

  it('stays in [0, 1)', () => {
    const rng = seededRandom(7);
    for (let i = 0; i < 1000; i++) {
      const v = rng();
      expect(v).toBeGreaterThanOrEqual(0);
      expect(v).toBeLessThan(1);
    }
  });
});

describe('randomInt and pick', () => {
  it('map the generator onto a range', () => {
    expect(randomInt(() => 0, 10)).toBe(0);
    expect(randomInt(() => 0.999, 10)).toBe(9);
    expect(pick(() => 0.5, ['a', 'b', 'c'])).toBe('b');
  });

  it('refuses to pick from an empty list', () => {
    expect(() => pick(systemRandom, [])).toThrow(RangeError);
  });
});
