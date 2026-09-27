import { afterEach, describe, expect, it, vi } from 'vitest';
import { Word } from '../../src/core/word';
import { LOOKAHEAD_WORDS, renderWord, WordsView } from '../../src/ui/wordsView';

const LINE = 40;
const PER_LINE = 4;

/** Lays words out four to a line, since jsdom has no layout engine. */
function fakeLayout() {
  vi.spyOn(HTMLElement.prototype, 'offsetTop', 'get').mockImplementation(function (
    this: HTMLElement,
  ) {
    const word = this.classList.contains('word') ? this : this.closest('.word');
    if (!word?.parentElement) return 0;
    const i = [...word.parentElement.children].indexOf(word);
    return Math.floor(i / PER_LINE) * LINE;
  });
  vi.spyOn(HTMLElement.prototype, 'offsetLeft', 'get').mockImplementation(function (
    this: HTMLElement,
  ) {
    return this.classList.contains('letter')
      ? [...(this.parentElement?.children ?? [])].indexOf(this) * 10
      : 0;
  });
  vi.spyOn(HTMLElement.prototype, 'offsetWidth', 'get').mockReturnValue(10);
}

const makeWords = (n: number) => Array.from({ length: n }, (_, i) => new Word(`w${i}`));

function setup() {
  const root = document.createElement('div');
  const view = new WordsView(root);
  const texts = () => [...root.querySelectorAll('.word')].map((w) => w.textContent);
  const caret = () => root.querySelector<HTMLElement>('.caret')?.style.transform;
  return { root, view, texts, caret };
}

afterEach(() => {
  vi.restoreAllMocks();
});

describe('renderWord', () => {
  it('marks correct, incorrect and extra letters', () => {
    const node = renderWord(new Word('cat', 'cxtss'), 'active', false);
    const classes = [...node.querySelectorAll('.letter')].map((l) => l.className);
    expect(classes).toEqual([
      'letter correct',
      'letter incorrect',
      'letter correct',
      'letter extra',
      'letter extra',
    ]);
    expect(node.textContent).toBe('catss');
    expect(node.className).toBe('word active');
  });

  it('shows untyped letters plainly and underlines committed mistakes', () => {
    const node = renderWord(new Word('dog', 'd'), 'error', false);
    expect(node.className).toBe('word error');
    expect(node.querySelectorAll('.letter:not(.correct)')).toHaveLength(2);
  });

  it('shows whatever was typed in free typing', () => {
    const node = renderWord(new Word('', 'hey'), 'active', true);
    expect(node.textContent).toBe('hey');
    expect(node.querySelectorAll('.correct')).toHaveLength(3);
  });
});

describe('WordsView', () => {
  it('renders a window of words ahead of the cursor', () => {
    const { view, texts } = setup();
    view.render(makeWords(200), 0, false);
    expect(texts()).toHaveLength(LOOKAHEAD_WORDS);
    expect(texts()[0]).toBe('w0');
  });

  it('only replaces words whose state changed', () => {
    const { root, view } = setup();
    const words = makeWords(10);
    view.render(words, 0, false);
    const before = [...root.querySelectorAll('.word')];
    words[0]!.typed = 'w';
    view.render(words, 0, false);
    const after = [...root.querySelectorAll('.word')];
    expect(after[0]).not.toBe(before[0]);
    expect(after.slice(1)).toEqual(before.slice(1));
  });

  it('drops the top line once the cursor reaches the third line', () => {
    fakeLayout();
    const { view, texts } = setup();
    const words = makeWords(100);
    view.render(words, 7, false);
    expect(texts()[0]).toBe('w0');
    view.render(words, 8, false);
    expect(texts()[0]).toBe('w4');
    view.render(words, 13, false);
    expect(texts()[0]).toBe('w8');
  });

  it('re-renders from the cursor after backspacing past the visible text', () => {
    fakeLayout();
    const { view, texts } = setup();
    const words = makeWords(100);
    view.render(words, 12, false);
    expect(texts()[0]).toBe('w8');
    view.render(words, 2, false);
    expect(texts()[0]).toBe('w2');
  });

  it('places the caret at the next letter, or after the last', () => {
    fakeLayout();
    const { view, caret } = setup();
    const words = [new Word('abc', 'a'), new Word('de')];
    view.render(words, 0, false);
    expect(caret()).toBe('translate(10px, 0px)');
    words[0]!.typed = 'abcx';
    view.render(words, 0, false);
    expect(caret()).toBe('translate(40px, 0px)');
  });

  it('places the caret at the start of an empty free-typing word', () => {
    fakeLayout();
    const { view, caret } = setup();
    view.render([new Word('')], 0, true);
    expect(caret()).toBe('translate(0px, 0px)');
  });

  it('toggles blinking and resets', () => {
    const { root, view, texts } = setup();
    view.setIdle(true);
    expect(root.querySelector('.caret')?.classList.contains('idle')).toBe(true);
    view.render(makeWords(5), 0, false);
    view.reset();
    expect(texts()).toEqual([]);
  });
});
