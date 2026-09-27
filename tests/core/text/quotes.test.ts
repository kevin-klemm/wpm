import { describe, expect, it } from 'vitest';
import { fitsLength, parseQuotes, pickQuote, splitWords } from '../../../src/core/text/quotes';
import { QUOTES } from '../../helpers';

describe('fitsLength', () => {
  it('bands quotes by character count', () => {
    expect(fitsLength('short', 100)).toBe(true);
    expect(fitsLength('short', 101)).toBe(false);
    expect(fitsLength('medium', 101)).toBe(true);
    expect(fitsLength('medium', 181)).toBe(false);
    expect(fitsLength('long', 181)).toBe(true);
    expect(fitsLength('all', 5)).toBe(true);
  });
});

describe('pickQuote', () => {
  it('picks from the requested band', () => {
    expect(pickQuote(QUOTES, 'short', () => 0)).toBe(QUOTES[0]);
    expect(pickQuote(QUOTES, 'medium', () => 0)).toBe(QUOTES[1]);
    expect(pickQuote(QUOTES, 'long', () => 0)).toBe(QUOTES[2]);
  });

  it('falls back to every quote when the band is empty', () => {
    const onlyShort = [QUOTES[0]!];
    expect(pickQuote(onlyShort, 'long', () => 0)).toBe(QUOTES[0]);
  });
});

describe('splitWords', () => {
  it('splits on any whitespace', () => {
    expect(splitWords('  a  b\nc\t d ')).toEqual(['a', 'b', 'c', 'd']);
  });
});

describe('parseQuotes', () => {
  it('accepts well-formed data and trims text', () => {
    expect(parseQuotes([{ text: ' hi ', source: 's' }, { text: 'yo' }])).toEqual([
      { text: 'hi', source: 's' },
      { text: 'yo', source: '' },
    ]);
  });

  it('rejects malformed data', () => {
    expect(() => parseQuotes({})).toThrow(TypeError);
    expect(() => parseQuotes([{ text: '  ' }])).toThrow(/quote 0/);
    expect(() => parseQuotes([null])).toThrow(TypeError);
  });
});
