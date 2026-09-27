import { describe, expect, it, vi } from 'vitest';
import type { TestSettings } from '../../src/core/settings';
import { SettingsBar } from '../../src/ui/settingsBar';
import { settings } from '../helpers';

function setup(initial: TestSettings) {
  const root = document.createElement('nav');
  const bar = new SettingsBar(root);
  const onChange = vi.fn<(s: TestSettings) => void>();
  bar.onChange(onChange);
  bar.render(initial);
  const button = (label: string) => {
    const found = [...root.querySelectorAll('button')].find((b) => b.textContent === label);
    if (!found) throw new Error(`no button ${label}`);
    return found;
  };
  const labels = () => [...root.querySelectorAll('button')].map((b) => b.textContent);
  return { root, onChange, button, labels };
}

describe('SettingsBar', () => {
  it('shows modifiers, modes, durations and languages for time mode', () => {
    const { labels, button } = setup(settings({ mode: 'time', seconds: 60 }));
    expect(labels()).toEqual([
      'punctuation',
      'numbers',
      'time',
      'words',
      'quote',
      'zen',
      '15',
      '30',
      '60',
      '120',
      'english',
      'english 1k',
    ]);
    expect(button('60').getAttribute('aria-pressed')).toBe('true');
    expect(button('60').classList.contains('active')).toBe(true);
    expect(button('30').getAttribute('aria-pressed')).toBe('false');
  });

  it('shows word counts in words mode and quote lengths in quote mode', () => {
    expect(setup(settings({ mode: 'words' })).labels()).toContain('100');
    const quote = setup(settings({ mode: 'quote' })).labels();
    expect(quote).toEqual(['time', 'words', 'quote', 'zen', 'short', 'medium', 'long', 'all']);
  });

  it('shows only modes in zen', () => {
    expect(setup(settings({ mode: 'zen' })).labels()).toEqual(['time', 'words', 'quote', 'zen']);
  });

  it.each<[string, Partial<TestSettings>]>([
    ['punctuation', { punctuation: true }],
    ['numbers', { numbers: true }],
    ['words', { mode: 'words' }],
    ['120', { seconds: 120 }],
    ['english 1k', { language: 'english1k' }],
  ])('reports the settings produced by clicking %s', (label, change) => {
    const initial = settings({ mode: 'time' });
    const { onChange, button } = setup(initial);
    button(label).click();
    expect(onChange).toHaveBeenCalledWith({ ...initial, ...change });
  });

  it('reports word count and quote length changes', () => {
    const words = setup(settings({ mode: 'words' }));
    words.button('50').click();
    expect(words.onChange).toHaveBeenCalledWith(expect.objectContaining({ wordCount: 50 }));

    const quote = setup(settings({ mode: 'quote' }));
    quote.button('long').click();
    expect(quote.onChange).toHaveBeenCalledWith(expect.objectContaining({ quoteLength: 'long' }));
  });

  it('ignores clicks that miss the buttons', () => {
    const { root, onChange } = setup(settings());
    root.click();
    expect(onChange).not.toHaveBeenCalled();
  });

  it('ignores clicks before the first render', () => {
    const root = document.createElement('nav');
    root.append(Object.assign(document.createElement('button'), { type: 'button' }));
    root.querySelector('button')?.setAttribute('data-group', 'mode');
    const bar = new SettingsBar(root);
    const onChange = vi.fn();
    bar.onChange(onChange);
    root.querySelector('button')?.click();
    expect(onChange).not.toHaveBeenCalled();
  });
});
