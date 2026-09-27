import { describe, expect, it } from 'vitest';
import { counterText, seconds, whole } from '../../src/ui/format';
import { TestFactory } from '../../src/core/factory';
import { seededRandom } from '../../src/core/random';
import { ManualClock, settings, TEST_CONTENT, typeText } from '../helpers';

function prepare(overrides: Parameters<typeof settings>[0]) {
  const clock = new ManualClock();
  const { test } = new TestFactory(TEST_CONTENT, seededRandom(1), clock).create(
    settings(overrides),
  );
  return { test, clock };
}

describe('number formatting', () => {
  it('rounds to whole numbers and formats seconds', () => {
    expect(whole(72.5)).toBe('73');
    expect(seconds(29_840)).toBe('29.8s');
  });
});

describe('counterText', () => {
  it('counts down whole seconds in time mode', () => {
    const { test, clock } = prepare({ mode: 'time', seconds: 30 });
    expect(counterText(test)).toBe('30');
    test.type('a');
    clock.advance(1_200);
    expect(counterText(test)).toBe('29');
  });

  it('shows words done in finite modes', () => {
    const { test } = prepare({ mode: 'words', wordCount: 10 });
    expect(counterText(test)).toBe('0/10');
    typeText(test, `${test.wordList[0]?.target ?? ''} `);
    expect(counterText(test)).toBe('1/10');
  });

  it('counts elapsed seconds while free typing', () => {
    const { test, clock } = prepare({ mode: 'zen' });
    test.type('a');
    clock.advance(4_900);
    expect(counterText(test)).toBe('4');
  });
});
