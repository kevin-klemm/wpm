import { describe, expect, it } from 'vitest';
import { SpeedSampler } from '../../src/core/sampler';

describe('SpeedSampler', () => {
  it('records one sample per whole second', () => {
    const s = new SpeedSampler();
    s.tick(500, { good: 5, raw: 5 });
    expect(s.samples).toHaveLength(0);
    s.tick(1000, { good: 10, raw: 12 });
    s.tick(1400, { good: 12, raw: 14 });
    s.tick(2000, { good: 20, raw: 22 });
    expect(s.samples).toEqual([
      { second: 1, wpm: 120, raw: 144, errors: 0 },
      { second: 2, wpm: 120, raw: 120, errors: 0 },
    ]);
  });

  it('fills missed seconds with the average rate and puts errors in the last', () => {
    const s = new SpeedSampler();
    s.noteError();
    s.tick(3000, { good: 30, raw: 30 });
    expect(s.samples.map((x) => [x.second, x.wpm, x.errors])).toEqual([
      [1, 120, 0],
      [2, 120, 0],
      [3, 120, 1],
    ]);
  });

  it('never reports negative speed after deletions', () => {
    const s = new SpeedSampler();
    s.tick(1000, { good: 10, raw: 10 });
    s.tick(2000, { good: 4, raw: 6 });
    expect(s.samples[1]).toMatchObject({ wpm: 0, raw: 0 });
  });

  it('records a trailing partial second of at least half a second', () => {
    const s = new SpeedSampler();
    s.tick(1000, { good: 10, raw: 10 });
    s.finish(1500, { good: 15, raw: 15 });
    expect(s.samples.at(-1)).toEqual({ second: 1.5, wpm: 120, raw: 120, errors: 0 });
  });

  it('folds a shorter trailing sliver into the previous sample', () => {
    const s = new SpeedSampler();
    s.tick(1000, { good: 10, raw: 10 });
    s.noteError();
    s.finish(1200, { good: 11, raw: 11 });
    expect(s.samples).toEqual([{ second: 1, wpm: 120, raw: 120, errors: 1 }]);
  });

  it('always records something for a test under a second', () => {
    const s = new SpeedSampler();
    s.finish(300, { good: 5, raw: 5 });
    expect(s.samples).toEqual([{ second: 0.3, wpm: 200, raw: 200, errors: 0 }]);
  });

  it('records nothing for a test with no time', () => {
    const s = new SpeedSampler();
    s.noteError();
    s.finish(0, { good: 0, raw: 0 });
    expect(s.samples).toEqual([]);
  });
});
