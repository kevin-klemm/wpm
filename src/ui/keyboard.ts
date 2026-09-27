/** What the user asked for, independent of which key they pressed. */
export type Command =
  | { readonly kind: 'type'; readonly char: string }
  | { readonly kind: 'backspace' }
  | { readonly kind: 'deleteWord' }
  | { readonly kind: 'restart' }
  | { readonly kind: 'end' };

/** The parts of a `KeyboardEvent` the mapping looks at. */
export type KeyInput = Pick<
  KeyboardEvent,
  'key' | 'ctrlKey' | 'altKey' | 'metaKey' | 'isComposing'
>;

/**
 * Maps a key press to a command, or `null` if the key should be left to the
 * browser (shortcuts such as Cmd+R, modifier keys, function keys).
 *
 * - `Tab` restarts with new text, `Escape` ends a free-typing session.
 * - `Backspace` deletes a character; with Ctrl, Alt or Cmd it deletes a word.
 * - Any single printable character, including space, is typed. Ctrl on its
 *   own marks a shortcut, but Ctrl+Alt is AltGr on Windows and still types.
 */
export function commandForKey(e: KeyInput): Command | null {
  if (e.isComposing) return null;
  switch (e.key) {
    case 'Tab':
      return { kind: 'restart' };
    case 'Escape':
      return { kind: 'end' };
    case 'Backspace':
      return e.ctrlKey || e.altKey || e.metaKey ? { kind: 'deleteWord' } : { kind: 'backspace' };
  }
  // Named keys (Shift, ArrowLeft, F5, Dead...) have multi-character names.
  if (!/^.$/u.test(e.key)) return null;
  if (e.metaKey || (e.ctrlKey && !e.altKey)) return null;
  return { kind: 'type', char: e.key };
}
