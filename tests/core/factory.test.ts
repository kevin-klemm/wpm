import { describe, expect, it } from 'vitest';
import { TestFactory } from '../../src/core/factory';
import { seededRandom } from '../../src/core/random';
import { ManualClock, QUOTES, settings, TEST_CONTENT, typeText } from '../helpers';

const factory = () => new TestFactory(TEST_CONTENT, seededRandom(3), new ManualClock());

describe('TestFactory.create', () => {
  it('builds a fixed-length words test from the chosen language', () => {
    const { test, quote } = factory().create(settings({ mode: 'words', wordCount: 7 }));
    expect(test.wordList).toHaveLength(7);
    expect(test.targets.every((w) => ['alpha', 'beta', 'gamma'].includes(w))).toBe(true);
    expect(quote).toBeNull();
  });

  it('uses the selected language', () => {
    const { test } = factory().create(settings({ mode: 'words', language: 'english1k' }));
    expect(test.targets.every((w) => ['one', 'two'].includes(w))).toBe(true);
  });

  it('builds a timed test with a limit', () => {
    const { test } = factory().create(settings({ mode: 'time', seconds: 60 }));
    expect(test.remainingMs).toBe(60_000);
  });

  it('builds a quote test from a passage of the requested length', () => {
    const { test, quote } = factory().create(settings({ mode: 'quote', quoteLength: 'short' }));
    expect(quote).toEqual(QUOTES[0]);
    expect(test.targets).toEqual(['short', 'one', 'here']);
  });

  it('builds a free-typing test with no target text', () => {
    const { test } = factory().create(settings({ mode: 'zen' }));
    expect(test.isFreeform).toBe(true);
    expect(test.targets).toEqual(['']);
  });
});

describe('TestFactory.repeat', () => {
  it('replays the same words', () => {
    const f = factory();
    const first = f.create(settings({ mode: 'words', wordCount: 5 }));
    typeText(first.test, 'abc');
    const again = f.repeat(first);
    expect(again.test.targets).toEqual(first.test.targets);
    expect(again.test.isStarted).toBe(false);
  });

  it('keeps the quote', () => {
    const f = factory();
    const first = f.create(settings({ mode: 'quote', quoteLength: 'long' }));
    expect(f.repeat(first).quote).toBe(first.quote);
  });

  it('lets a repeated timed test run past the replayed words', () => {
    const f = factory();
    const first = f.create(settings({ mode: 'time' }));
    const again = f.repeat(first);
    const n = again.test.wordList.length;
    for (let i = 0; i < n; i++) typeText(again.test, `${again.test.wordList[i]?.target ?? ''} `);
    expect(again.test.isFinished).toBe(false);
    expect(again.test.wordList.length).toBeGreaterThan(n);
  });

  it('repeats free typing as an empty page', () => {
    const f = factory();
    const first = f.create(settings({ mode: 'zen' }));
    typeText(first.test, 'hello there');
    expect(f.repeat(first).test.targets).toEqual(['']);
  });
});
