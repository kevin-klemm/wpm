import { el } from './dom';

/** What the status line shows while a test runs. */
export interface StatusModel {
  /** Time left, words done, or seconds elapsed, depending on the mode. */
  readonly counter: string;
  /** Current speed, or `null` before the test starts. */
  readonly liveWpm: number | null;
  /** How far through the test, from 0 to 1. */
  readonly progress: number;
}

/** The counter, live speed and progress bar around the text. */
export class StatusView {
  private readonly counterEl = el('span', { class: 'counter', 'aria-live': 'off' });
  private readonly wpmEl = el('span', { class: 'live-wpm' });
  private readonly barEl = el('div', { class: 'progress-fill' });

  constructor(root: HTMLElement) {
    root.replaceChildren(
      el('div', { class: 'status-line' }, [this.counterEl, this.wpmEl]),
      el('div', { class: 'progress', 'aria-hidden': 'true' }, [this.barEl]),
    );
  }

  render(model: StatusModel): void {
    this.counterEl.textContent = model.counter;
    this.wpmEl.textContent = model.liveWpm === null ? '' : `${Math.round(model.liveWpm)} wpm`;
    const pct = Math.min(1, Math.max(0, model.progress)) * 100;
    this.barEl.style.width = `${pct}%`;
  }
}
