import { describe, expect, it } from 'vitest';
import { rulesFor } from '../../src/core/rules';
import { settings } from '../helpers';

describe('rulesFor', () => {
  it('gives time mode a limit and endless text', () => {
    expect(rulesFor(settings({ mode: 'time', seconds: 15 }))).toEqual({
      timeLimitMs: 15_000,
      endsWithText: false,
      freeform: false,
    });
  });

  it('ends words and quote modes with their text', () => {
    for (const mode of ['words', 'quote'] as const) {
      expect(rulesFor(settings({ mode }))).toEqual({
        timeLimitMs: null,
        endsWithText: true,
        freeform: false,
      });
    }
  });

  it('makes zen free typing', () => {
    expect(rulesFor(settings({ mode: 'zen' }))).toEqual({
      timeLimitMs: null,
      endsWithText: false,
      freeform: true,
    });
  });
});
