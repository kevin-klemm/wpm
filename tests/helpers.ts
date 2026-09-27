import type { Clock } from '../src/core/clock';
import type { ContentProvider } from '../src/core/factory';
import { rulesFor } from '../src/core/rules';
import { DEFAULT_SETTINGS, type TestSettings } from '../src/core/settings';
import type { Quote } from '../src/core/text/quotes';
import { EmptySource, ReplaySource, type TextSource } from '../src/core/text/sources';
import { TypingTest } from '../src/core/typingTest';

/** A clock that only moves when told to. */
export class ManualClock implements Clock {
  constructor(private t = 1_000) {}

  now(): number {
    return this.t;
  }

  advance(ms: number): void {
    this.t += ms;
  }
}

/** Settings with overrides. */
export function settings(overrides: Partial<TestSettings> = {}): TestSettings {
  return { ...DEFAULT_SETTINGS, ...overrides };
}

/** A test over exactly `targets`, followed by `next` when those run out. */
export function fixedTest(
  targets: readonly string[],
  overrides: Partial<TestSettings> = { mode: 'words' },
  next: TextSource = new EmptySource(),
): { test: TypingTest; clock: ManualClock } {
  const clock = new ManualClock();
  const test = new TypingTest(
    rulesFor(settings(overrides)),
    new ReplaySource(targets, next),
    clock,
  );
  return { test, clock };
}

/** Feeds a string through the test one character at a time. */
export function typeText(test: TypingTest, text: string): void {
  for (const c of text) test.type(c);
}

export const QUOTES: readonly Quote[] = [
  { text: 'short one here', source: 'a' },
  {
    text: 'a medium length passage that runs a little over one hundred characters so it lands in the middle band',
    source: 'b',
  },
  { text: 'x '.repeat(100).trim(), source: 'c' },
];

/** Small, predictable content for factory and app tests. */
export const TEST_CONTENT: ContentProvider = {
  words: (language) => (language === 'english' ? ['alpha', 'beta', 'gamma'] : ['one', 'two']),
  quotes: () => QUOTES,
};
