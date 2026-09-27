import { describe, expect, it } from 'vitest';
import { el, svg } from '../../src/ui/dom';

describe('el', () => {
  it('sets class, text, attributes and children', () => {
    const node = el('button', { class: 'x', text: 'go', type: 'button', 'data-n': 3 }, [
      el('span'),
    ]);
    expect(node.className).toBe('x');
    expect(node.getAttribute('type')).toBe('button');
    expect(node.dataset.n).toBe('3');
    expect(node.textContent).toBe('go');
    expect(node.children).toHaveLength(1);
  });

  it('handles boolean and undefined attributes', () => {
    const node = el('div', { hidden: true, draggable: false, title: undefined }, ['text']);
    expect(node.hasAttribute('hidden')).toBe(true);
    expect(node.hasAttribute('draggable')).toBe(false);
    expect(node.hasAttribute('title')).toBe(false);
    expect(node.textContent).toBe('text');
  });
});

describe('svg', () => {
  it('creates namespaced elements', () => {
    const node = svg('circle', { r: 4 });
    expect(node.namespaceURI).toBe('http://www.w3.org/2000/svg');
    expect(node.getAttribute('r')).toBe('4');
  });
});
