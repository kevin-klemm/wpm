import { describe, expect, it } from 'vitest';
import { commandForKey, type KeyInput } from '../../src/ui/keyboard';

const key = (k: string, mods: Partial<KeyInput> = {}): KeyInput => ({
  key: k,
  ctrlKey: false,
  altKey: false,
  metaKey: false,
  isComposing: false,
  ...mods,
});

describe('commandForKey', () => {
  it('types printable characters, including space and non-Latin letters', () => {
    expect(commandForKey(key('a'))).toEqual({ kind: 'type', char: 'a' });
    expect(commandForKey(key(' '))).toEqual({ kind: 'type', char: ' ' });
    expect(commandForKey(key('é'))).toEqual({ kind: 'type', char: 'é' });
  });

  it('maps control keys', () => {
    expect(commandForKey(key('Tab'))).toEqual({ kind: 'restart' });
    expect(commandForKey(key('Escape'))).toEqual({ kind: 'end' });
    expect(commandForKey(key('Backspace'))).toEqual({ kind: 'backspace' });
  });

  it.each([{ ctrlKey: true }, { altKey: true }, { metaKey: true }])(
    'deletes a word with backspace and %o',
    (mods) => {
      expect(commandForKey(key('Backspace', mods))).toEqual({ kind: 'deleteWord' });
    },
  );

  it('leaves shortcuts and named keys to the browser', () => {
    expect(commandForKey(key('r', { metaKey: true }))).toBeNull();
    expect(commandForKey(key('c', { ctrlKey: true }))).toBeNull();
    expect(commandForKey(key('Shift'))).toBeNull();
    expect(commandForKey(key('ArrowLeft'))).toBeNull();
    expect(commandForKey(key('Dead'))).toBeNull();
  });

  it('still types with AltGr, which reports Ctrl+Alt', () => {
    expect(commandForKey(key('@', { ctrlKey: true, altKey: true }))).toEqual({
      kind: 'type',
      char: '@',
    });
  });

  it('ignores keys pressed mid-composition', () => {
    expect(commandForKey(key('a', { isComposing: true }))).toBeNull();
  });
});
