import type { ReadonlyWord } from '../core/word';
import { el } from './dom';

/** Words rendered ahead of the cursor; comfortably more than fits on screen. */
export const LOOKAHEAD_WORDS = 60;

/** The line, counting from 0 at the top, that the cursor is kept above. */
export const SCROLL_LINE = 2;

type WordState = 'typed' | 'error' | 'active' | 'pending';

interface RenderedWord {
  readonly el: HTMLElement;
  readonly signature: string;
}

/**
 * Renders the text being typed and the caret.
 *
 * Only a window of words is in the DOM: from the first visible line to a
 * fixed distance past the cursor. When the cursor reaches the third line the
 * top line is dropped, so the active line stays in the middle, the way
 * monkeytype scrolls. Words are updated individually and only when their
 * typed text or state changes, so a keystroke touches one or two elements.
 */
export class WordsView {
  private readonly wordsEl: HTMLElement;
  private readonly caretEl: HTMLElement;
  private first = 0;
  private rendered: RenderedWord[] = [];

  constructor(viewport: HTMLElement) {
    this.wordsEl = el('div', { class: 'words' });
    this.caretEl = el('div', { class: 'caret', 'aria-hidden': 'true' });
    viewport.replaceChildren(this.wordsEl, this.caretEl);
  }

  /** Forgets everything rendered, for a new test. */
  reset(): void {
    this.first = 0;
    this.rendered = [];
    this.wordsEl.replaceChildren();
  }

  render(words: readonly ReadonlyWord[], index: number, freeform: boolean): void {
    if (index < this.first) {
      // Backspacing into a line that has scrolled away: start from the cursor.
      this.first = index;
      this.rendered = [];
      this.wordsEl.replaceChildren();
    }
    const end = Math.min(words.length, index + LOOKAHEAD_WORDS);
    for (let i = this.first; i < end; i++) {
      const word = words[i];
      if (word) this.update(i - this.first, word, stateOf(word, i, index), freeform);
    }
    this.truncate(end - this.first);
    this.scroll(index);
    this.placeCaret(index, words[index]);
  }

  private update(slot: number, word: ReadonlyWord, state: WordState, freeform: boolean): void {
    const signature = `${state}\u0000${word.typed}\u0000${word.target}`;
    const existing = this.rendered[slot];
    if (existing?.signature === signature) return;

    const node = renderWord(word, state, freeform);
    if (existing) existing.el.replaceWith(node);
    else this.wordsEl.append(node);
    this.rendered[slot] = { el: node, signature };
  }

  private truncate(count: number): void {
    for (const stale of this.rendered.splice(count)) stale.el.remove();
  }

  /** Drops whole lines from the top until the cursor is above {@link SCROLL_LINE}. */
  private scroll(index: number): void {
    for (;;) {
      const tops = this.rendered.map((r) => r.el.offsetTop);
      const firstTop = tops[0];
      const activeTop = tops[index - this.first];
      if (firstTop === undefined || activeTop === undefined) return;

      const lineTops = [...new Set(tops.filter((t) => t <= activeTop))];
      if (lineTops.length <= SCROLL_LINE) return;

      const topLine = tops.filter((t) => t === firstTop).length;
      for (const gone of this.rendered.splice(0, topLine)) gone.el.remove();
      this.first += topLine;
    }
  }

  private placeCaret(index: number, word: ReadonlyWord | undefined): void {
    const node = this.rendered[index - this.first]?.el;
    if (!node || !word) return;
    const letters = node.querySelectorAll<HTMLElement>('.letter');
    const at = letters[word.typed.length];
    const last = letters[letters.length - 1];

    let left = node.offsetLeft;
    let top = node.offsetTop;
    if (at) {
      left = at.offsetLeft;
      top = at.offsetTop;
    } else if (last) {
      left = last.offsetLeft + last.offsetWidth;
      top = last.offsetTop;
    }
    this.caretEl.style.transform = `translate(${left}px, ${top}px)`;
  }

  /** Whether the caret should blink, which it does while the user is idle. */
  setIdle(idle: boolean): void {
    this.caretEl.classList.toggle('idle', idle);
  }
}

function stateOf(word: ReadonlyWord, i: number, index: number): WordState {
  if (i === index) return 'active';
  if (i > index) return 'pending';
  return word.isCorrect ? 'typed' : 'error';
}

/**
 * Builds one word. Correct letters are drawn in the text colour, wrong ones
 * show the expected letter in the error colour, and characters typed past the
 * end are appended in a darker error colour. In free typing there is no target,
 * so everything typed is simply shown.
 */
export function renderWord(word: ReadonlyWord, state: WordState, freeform: boolean): HTMLElement {
  const classes = ['word'];
  if (state === 'active') classes.push('active');
  if (state === 'error') classes.push('error');
  const node = el('div', { class: classes.join(' ') });

  if (freeform) {
    for (const c of word.typed) node.append(letter(c, 'correct'));
    return node;
  }
  for (let i = 0; i < word.target.length; i++) {
    const expected = word.target.charAt(i);
    const typed = word.typed[i];
    const cls = typed === undefined ? '' : typed === expected ? 'correct' : 'incorrect';
    node.append(letter(expected, cls));
  }
  for (const c of word.extra) node.append(letter(c, 'extra'));
  return node;
}

function letter(char: string, cls: string): HTMLElement {
  return el('span', { class: cls ? `letter ${cls}` : 'letter', text: char });
}
