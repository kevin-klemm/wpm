import type { TestStats } from '../core/typingTest';
import type { Quote } from '../core/text/quotes';
import type { PersonalBestOutcome } from '../storage/personalBests';
import { SpeedChart } from './chart';
import { el } from './dom';
import { seconds, whole } from './format';

/** Everything the results screen shows. */
export interface ResultModel {
  readonly label: string;
  readonly stats: TestStats;
  readonly quote: Quote | null;
  /** How the result compared with the personal best, or `null` if not eligible. */
  readonly personalBest: PersonalBestOutcome | null;
}

type Action = 'next' | 'repeat';

/** The results screen: headline speed, the supporting numbers, and the chart. */
export class ResultView {
  private readonly summaryEl = el('div', { class: 'result-summary' });
  private readonly chart: SpeedChart;
  private readonly listeners: ((action: Action) => void)[] = [];

  constructor(root: HTMLElement) {
    const chartEl = el('div', { class: 'result-chart' });
    const actions = el('div', { class: 'result-actions' }, [
      el('button', { type: 'button', class: 'action', 'data-action': 'next', text: 'next test' }),
      el('button', {
        type: 'button',
        class: 'action',
        'data-action': 'repeat',
        text: 'repeat test',
      }),
    ]);
    actions.addEventListener('click', (e) => {
      const button = (e.target as Element).closest<HTMLButtonElement>('button[data-action]');
      if (!button) return;
      button.blur();
      const action = button.dataset.action as Action;
      for (const l of this.listeners) l(action);
    });
    root.replaceChildren(this.summaryEl, chartEl, actions);
    this.chart = new SpeedChart(chartEl);
  }

  onAction(listener: (action: Action) => void): void {
    this.listeners.push(listener);
  }

  render(model: ResultModel): void {
    const { stats } = model;
    const c = stats.chars;
    this.summaryEl.replaceChildren(
      el('div', { class: 'headline' }, [
        stat('wpm', whole(stats.wpm), 'hero'),
        stat('acc', `${whole(stats.accuracy)}%`, 'hero secondary'),
      ]),
      el('div', { class: 'details' }, [
        stat('test', model.label),
        stat('raw', whole(stats.rawWpm)),
        stat('consistency', `${whole(stats.consistency)}%`),
        stat(
          'characters',
          `${c.correct}/${c.incorrect}/${c.extra}/${c.missed}`,
          '',
          'correct / incorrect / extra / missed',
        ),
        stat('time', seconds(stats.durationMs)),
      ]),
      ...personalBest(model.personalBest),
      ...quoteSource(model.quote),
    );
    this.chart.render(stats.samples);
  }
}

function stat(label: string, value: string, cls = '', title?: string): HTMLElement {
  return el('div', { class: `stat ${cls}`.trim(), title }, [
    el('div', { class: 'stat-label', text: label }),
    el('div', { class: 'stat-value', text: value }),
  ]);
}

function personalBest(outcome: PersonalBestOutcome | null): HTMLElement[] {
  if (!outcome) return [];
  if (outcome.isNewBest) {
    const previous = outcome.previous ? ` (was ${whole(outcome.previous.wpm)} wpm)` : '';
    return [
      el('p', { class: 'pb new' }, [
        el('span', { class: 'pb-icon', 'aria-hidden': 'true', text: '★' }),
        `new personal best${previous}`,
      ]),
    ];
  }
  const best = outcome.previous ? `personal best: ${whole(outcome.previous.wpm)} wpm` : '';
  return best ? [el('p', { class: 'pb', text: best })] : [];
}

function quoteSource(quote: Quote | null): HTMLElement[] {
  return quote?.source ? [el('p', { class: 'quote-source', text: `— ${quote.source}` })] : [];
}
