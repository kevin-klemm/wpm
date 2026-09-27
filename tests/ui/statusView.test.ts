import { describe, expect, it } from 'vitest';
import { StatusView } from '../../src/ui/statusView';

describe('StatusView', () => {
  it('shows the counter, live speed and progress', () => {
    const root = document.createElement('div');
    const view = new StatusView(root);
    view.render({ counter: '12', liveWpm: 71.6, progress: 0.25 });
    expect(root.querySelector('.counter')?.textContent).toBe('12');
    expect(root.querySelector('.live-wpm')?.textContent).toBe('72 wpm');
    expect(root.querySelector<HTMLElement>('.progress-fill')?.style.width).toBe('25%');
  });

  it('hides speed before the start and clamps progress', () => {
    const root = document.createElement('div');
    const view = new StatusView(root);
    view.render({ counter: '0/10', liveWpm: null, progress: 1.4 });
    expect(root.querySelector('.live-wpm')?.textContent).toBe('');
    expect(root.querySelector<HTMLElement>('.progress-fill')?.style.width).toBe('100%');
  });
});
