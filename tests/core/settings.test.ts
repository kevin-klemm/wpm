import { describe, expect, it } from 'vitest';
import {
  DEFAULT_SETTINGS,
  normalizeSettings,
  settingsLabel,
  usesGeneratedWords,
} from '../../src/core/settings';
import { settings } from '../helpers';

describe('normalizeSettings', () => {
  it('returns defaults for anything that is not an object', () => {
    expect(normalizeSettings(undefined)).toEqual(DEFAULT_SETTINGS);
    expect(normalizeSettings('time')).toEqual(DEFAULT_SETTINGS);
    expect(normalizeSettings(null)).toEqual(DEFAULT_SETTINGS);
  });

  it('keeps valid values', () => {
    const s = settings({ mode: 'quote', quoteLength: 'long', punctuation: true, seconds: 60 });
    expect(normalizeSettings(JSON.parse(JSON.stringify(s)))).toEqual(s);
  });

  it('replaces malformed fields individually', () => {
    expect(
      normalizeSettings({
        mode: 'marathon',
        seconds: -5,
        wordCount: 2.5,
        quoteLength: 'tiny',
        language: 'klingon',
        punctuation: 'yes',
        numbers: true,
      }),
    ).toEqual({ ...DEFAULT_SETTINGS, numbers: true });
  });

  it('caps absurd lengths', () => {
    expect(normalizeSettings({ seconds: 10_000, wordCount: 5000 })).toMatchObject({
      seconds: DEFAULT_SETTINGS.seconds,
      wordCount: DEFAULT_SETTINGS.wordCount,
    });
  });
});

describe('settingsLabel', () => {
  it.each([
    [settings({ mode: 'time', seconds: 60 }), 'time 60'],
    [settings({ mode: 'words', wordCount: 50, punctuation: true }), 'words 50 punctuation'],
    [settings({ mode: 'time', numbers: true, language: 'english1k' }), 'time 30 english1k numbers'],
    [settings({ mode: 'quote', quoteLength: 'short', punctuation: true }), 'quote short'],
    [settings({ mode: 'zen', numbers: true }), 'zen'],
  ])('labels %o as %s', (s, label) => {
    expect(settingsLabel(s)).toBe(label);
  });
});

describe('usesGeneratedWords', () => {
  it('is true only for modes built from the word lists', () => {
    expect(usesGeneratedWords('time')).toBe(true);
    expect(usesGeneratedWords('words')).toBe(true);
    expect(usesGeneratedWords('quote')).toBe(false);
    expect(usesGeneratedWords('zen')).toBe(false);
  });
});
