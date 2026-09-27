import { describe, expect, it } from 'vitest';
import { seededRandom } from '../../src/core/random';
import { RandomWordSource } from '../../src/core/text/sources';
import { MAX_EXTRA_CHARS, REFILL_THRESHOLD, TypingTest } from '../../src/core/typingTest';
import { rulesFor } from '../../src/core/rules';
import { fixedTest, ManualClock, settings, typeText } from '../helpers';

const plain = { punctuation: false, numbers: false };

describe('TypingTest scoring', () => {
  it('scores a perfect run cleanly', () => {
    const { test, clock } = fixedTest(['the', 'quick', 'brown']);
    typeText(test, 'the quick brow');
    clock.advance(60_000);
    test.type('n');

    expect(test.isFinished).toBe(true);
    const stats = test.stats();
    // 15 characters including the two spaces is 3 words, in one minute.
    expect(stats.wpm).toBeCloseTo(3);
    expect(stats.rawWpm).toBeCloseTo(3);
    expect(stats.accuracy).toBe(100);
    expect(stats.chars).toEqual({ correct: 15, incorrect: 0, extra: 0, missed: 0 });
    expect(stats.durationMs).toBe(60_000);
  });

  it('does not let a correction erase the mistake from accuracy', () => {
    const { test } = fixedTest(['cat', 'dog']);
    typeText(test, 'cx');
    test.backspace();
    typeText(test, 'at do');
    test.type('g');
    // c x a t space d o g: 8 keystrokes, 1 wrong
    expect(test.stats().accuracy).toBeCloseTo(87.5);
    expect(test.stats().chars.incorrect).toBe(0);
  });

  it('gives a word left with a mistake nothing towards net speed', () => {
    const { test, clock } = fixedTest(['aaaa', 'bbbb', 'cccc']);
    typeText(test, 'aaax bbbb ccc');
    clock.advance(60_000);
    test.type('c');
    const stats = test.stats();
    expect(stats.wpm).toBeCloseTo(9 / 5);
    expect(stats.rawWpm).toBeCloseTo(14 / 5);
  });

  it('counts characters skipped with an early space as missed', () => {
    const { test } = fixedTest(['hello', 'world']);
    typeText(test, 'he wor');
    expect(test.stats().chars.missed).toBe(3);
  });

  it('caps characters typed past the end of a word', () => {
    const { test } = fixedTest(['ab', 'cd']);
    typeText(test, 'ab' + 'z'.repeat(MAX_EXTRA_CHARS + 5));
    expect(test.wordList[0]?.typed).toBe('ab' + 'z'.repeat(MAX_EXTRA_CHARS));
  });
});

describe('TypingTest navigation', () => {
  it('ignores a space before a word is started', () => {
    const { test } = fixedTest(['one', 'two']);
    test.type(' ');
    expect(test.index).toBe(0);
    expect(test.isStarted).toBe(false);
  });

  it('will not backspace into a correctly typed word', () => {
    const { test } = fixedTest(['one', 'two']);
    typeText(test, 'one ');
    test.backspace();
    expect(test.index).toBe(1);
    expect(test.wordList[0]?.typed).toBe('one');
  });

  it('backspaces into a mistyped word, deleting its last character', () => {
    const { test } = fixedTest(['one', 'two']);
    typeText(test, 'onx ');
    test.backspace();
    expect(test.index).toBe(0);
    expect(test.wordList[0]?.typed).toBe('on');
  });

  it('deletes a word, then steps back into a mistyped one', () => {
    const { test } = fixedTest(['one', 'two', 'six']);
    typeText(test, 'onx tw');
    test.deleteWord();
    expect(test.wordList[1]?.typed).toBe('');
    expect(test.index).toBe(1);
    test.deleteWord();
    expect(test.index).toBe(0);
    expect(test.wordList[0]?.typed).toBe('');
  });

  it('keeps a correct previous word when deleting from an empty word', () => {
    const { test } = fixedTest(['one', 'two']);
    typeText(test, 'one ');
    test.deleteWord();
    expect(test.index).toBe(1);
    expect(test.wordList[0]?.typed).toBe('one');
  });
});

describe('TypingTest finite modes', () => {
  it('ends on the last character of the last word', () => {
    const { test } = fixedTest(['hi', 'yo'], { mode: 'quote' });
    typeText(test, 'hi y');
    expect(test.isFinished).toBe(false);
    test.type('o');
    expect(test.isFinished).toBe(true);
  });

  it('ends on a space after a mistyped last word', () => {
    const { test } = fixedTest(['hi', 'yo']);
    typeText(test, 'hi ya');
    expect(test.isFinished).toBe(false);
    test.type(' ');
    expect(test.isFinished).toBe(true);
    expect(test.index).toBe(1);
  });

  it('reports progress through the words', () => {
    const { test } = fixedTest(['a', 'b', 'c', 'd']);
    expect(test.progress).toBe(0);
    typeText(test, 'a b ');
    expect(test.progress).toBe(0.5);
    expect(test.remainingMs).toBeNull();
  });

  it('ignores input once finished', () => {
    const { test } = fixedTest(['go']);
    typeText(test, 'go');
    test.type('x');
    test.backspace();
    test.deleteWord();
    test.space();
    expect(test.wordList[0]?.typed).toBe('go');
  });

  it('has a placeholder word when given no text', () => {
    const { test } = fixedTest([]);
    expect(test.wordList).toHaveLength(1);
    expect(test.targets).toEqual(['']);
  });
});

describe('TypingTest timed mode', () => {
  function timed(seconds = 15) {
    const clock = new ManualClock();
    const source = new RandomWordSource(['aa', 'bb', 'cc'], plain, seededRandom(1), Infinity, 30);
    const test = new TypingTest(rulesFor(settings({ mode: 'time', seconds })), source, clock);
    return { test, clock };
  }

  it('counts down from the limit once started', () => {
    const { test, clock } = timed(15);
    expect(test.remainingMs).toBe(15_000);
    clock.advance(5_000);
    expect(test.remainingMs).toBe(15_000);
    test.type('a');
    clock.advance(4_000);
    expect(test.remainingMs).toBe(11_000);
    expect(test.progress).toBeCloseTo(4 / 15);
  });

  it('keeps generating words ahead of the cursor', () => {
    const { test } = timed();
    expect(test.wordList).toHaveLength(30);
    for (let i = 0; i < 12; i++) typeText(test, `${test.wordList[test.index]?.target ?? ''} `);
    expect(test.wordList.length - test.index).toBeGreaterThan(REFILL_THRESHOLD);
  });

  it('expires at the limit and caps its duration there', () => {
    const { test, clock } = timed(15);
    test.type('a');
    clock.advance(15_400);
    expect(test.isExpired).toBe(true);
    test.type('a');
    expect(test.isFinished).toBe(true);
    expect(test.stats().durationMs).toBe(15_000);
    expect(test.wordList[0]?.typed).toBe('a');
  });

  it('finishes from a tick after the limit', () => {
    const { test, clock } = timed(15);
    test.type('a');
    clock.advance(20_000);
    test.tick();
    expect(test.isFinished).toBe(true);
    expect(test.elapsedMs).toBe(15_000);
  });

  it('samples speed each second', () => {
    const { test, clock } = timed(15);
    for (let s = 0; s < 3; s++) {
      typeText(test, `${test.wordList[test.index]?.target ?? ''} `);
      clock.advance(1_000);
      test.tick();
    }
    const stats = test.stats();
    expect(stats.samples.map((x) => x.second)).toEqual([1, 2, 3]);
    expect(stats.samples.every((x) => x.wpm === 36)).toBe(true);
    expect(stats.consistency).toBe(100);
  });

  it('does not sample before it starts', () => {
    const { test, clock } = timed();
    clock.advance(3_000);
    test.tick();
    expect(test.stats().samples).toEqual([]);
    expect(test.liveWpm).toBe(0);
  });
});

describe('TypingTest free typing', () => {
  function zen() {
    const clock = new ManualClock();
    const test = new TypingTest(
      rulesFor(settings({ mode: 'zen' })),
      { initial: () => [], more: () => [] },
      clock,
    );
    return { test, clock };
  }

  it('accepts anything and scores it all as correct', () => {
    const { test, clock } = zen();
    typeText(test, 'anything goes ');
    clock.advance(60_000);
    test.finish();
    const stats = test.stats();
    expect(test.isFreeform).toBe(true);
    expect(stats.accuracy).toBe(100);
    expect(stats.wpm).toBeCloseTo(14 / 5);
    expect(test.index).toBe(2);
    expect(test.progress).toBe(0);
  });

  it('lets backspace move freely between words', () => {
    const { test } = zen();
    typeText(test, 'ab cd ');
    test.backspace();
    expect(test.index).toBe(1);
    expect(test.wordList[1]?.typed).toBe('c');
  });

  it('only ends when told to', () => {
    const { test, clock } = zen();
    typeText(test, 'abc ');
    clock.advance(600_000);
    test.tick();
    expect(test.isFinished).toBe(false);
    test.finish();
    test.finish();
    expect(test.isFinished).toBe(true);
    expect(test.elapsedMs).toBe(600_000);
  });

  it('finishing before starting yields an empty result', () => {
    const { test } = zen();
    test.finish();
    expect(test.stats()).toMatchObject({ durationMs: 0, wpm: 0, accuracy: 0 });
  });
});

describe('TypingTest with an exhausted endless source', () => {
  it('finishes when a non-freeform source runs dry', () => {
    const clock = new ManualClock();
    const test = new TypingTest(
      rulesFor(settings({ mode: 'time' })),
      { initial: () => ['one'], more: () => [] },
      clock,
    );
    typeText(test, 'one ');
    expect(test.isFinished).toBe(true);
  });
});
