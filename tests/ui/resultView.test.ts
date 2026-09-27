import { describe, expect, it, vi } from 'vitest';
import type { TestStats } from '../../src/core/typingTest';
import { ResultView, type ResultModel } from '../../src/ui/resultView';

const stats: TestStats = {
  durationMs: 30_000,
  wpm: 71.6,
  rawWpm: 75.2,
  accuracy: 96.4,
  consistency: 81.2,
  chars: { correct: 180, incorrect: 4, extra: 1, missed: 2 },
  samples: [{ second: 1, wpm: 70, raw: 72, errors: 0 }],
};

function setup(overrides: Partial<ResultModel> = {}) {
  const root = document.createElement('section');
  const view = new ResultView(root);
  view.render({ label: 'time 30', stats, quote: null, personalBest: null, ...overrides });
  const value = (label: string) =>
    [...root.querySelectorAll('.stat')]
      .find((s) => s.querySelector('.stat-label')?.textContent === label)
      ?.querySelector('.stat-value')?.textContent;
  return { root, view, value };
}

describe('ResultView', () => {
  it('shows the headline and supporting numbers', () => {
    const { value, root } = setup();
    expect(value('wpm')).toBe('72');
    expect(value('acc')).toBe('96%');
    expect(value('raw')).toBe('75');
    expect(value('consistency')).toBe('81%');
    expect(value('characters')).toBe('180/4/1/2');
    expect(value('time')).toBe('30.0s');
    expect(value('test')).toBe('time 30');
    expect(root.querySelector('.chart')).not.toBeNull();
    expect(root.querySelector('.pb')).toBeNull();
  });

  it('celebrates a new personal best', () => {
    const { root } = setup({
      personalBest: {
        isNewBest: true,
        previous: { wpm: 64, rawWpm: 70, accuracy: 95, timestamp: 1 },
      },
    });
    expect(root.querySelector('.pb.new')?.textContent).toBe('★new personal best (was 64 wpm)');
  });

  it('marks a first result as a personal best', () => {
    const { root } = setup({ personalBest: { isNewBest: true, previous: null } });
    expect(root.querySelector('.pb.new')?.textContent).toBe('★new personal best');
  });

  it('shows the standing best otherwise', () => {
    const { root } = setup({
      personalBest: {
        isNewBest: false,
        previous: { wpm: 90, rawWpm: 95, accuracy: 99, timestamp: 1 },
      },
    });
    expect(root.querySelector('.pb')?.textContent).toBe('personal best: 90 wpm');
  });

  it('credits the quote', () => {
    const { root } = setup({ quote: { text: 'x', source: 'someone' } });
    expect(root.querySelector('.quote-source')?.textContent).toBe('— someone');
    const anonymous = setup({ quote: { text: 'x', source: '' } });
    expect(anonymous.root.querySelector('.quote-source')).toBeNull();
  });

  it('reports the chosen action', () => {
    const { root, view } = setup();
    const onAction = vi.fn();
    view.onAction(onAction);
    root.querySelector<HTMLButtonElement>('[data-action="repeat"]')?.click();
    root.querySelector<HTMLButtonElement>('[data-action="next"]')?.click();
    root.querySelector<HTMLElement>('.result-actions')?.click();
    expect(onAction.mock.calls).toEqual([['repeat'], ['next']]);
  });
});
