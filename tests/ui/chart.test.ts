import { afterEach, describe, expect, it, vi } from 'vitest';
import type { SpeedSample } from '../../src/core/sampler';
import {
  CHART_MARGIN,
  chartGeometry,
  linePath,
  nearestIndex,
  niceStep,
  SpeedChart,
  ticks,
} from '../../src/ui/chart';

const sample = (second: number, wpm: number, raw = wpm, errors = 0): SpeedSample => ({
  second,
  wpm,
  raw,
  errors,
});

afterEach(() => {
  vi.restoreAllMocks();
});

describe('niceStep and ticks', () => {
  it.each([
    [100, 4, 50],
    [87, 4, 50],
    [30, 6, 5],
    [15, 6, 5],
    [7, 6, 2],
    [0.5, 4, 1],
    [0, 4, 1],
    [900, 4, 500],
  ])('splits %d into ~%d steps of %d', (max, target, step) => {
    expect(niceStep(max, target)).toBe(step);
  });

  it('lists ticks from zero through the max', () => {
    expect(ticks(100, 25)).toEqual([0, 25, 50, 75, 100]);
  });
});

describe('chartGeometry', () => {
  const size = { width: 400, height: 200 };
  const g = chartGeometry([sample(1, 50, 60), sample(2, 80, 90, 2)], size);

  it('maps time to x and speed to y within the plot', () => {
    expect(g.plot).toEqual({
      left: CHART_MARGIN.left,
      right: 400 - CHART_MARGIN.right,
      top: CHART_MARGIN.top,
      bottom: 200 - CHART_MARGIN.bottom,
    });
    expect(g.wpm[1]?.x).toBe(g.plot.right);
    expect(g.wpm[0]?.x).toBeCloseTo((g.plot.left + g.plot.right) / 2);
    // 90 rounds the axis up to 100
    expect(g.yTicks.map((t) => t.value)).toEqual([0, 50, 100]);
    expect(g.yTicks[0]?.at).toBe(g.plot.bottom);
    expect(g.wpm[0]?.y).toBeCloseTo((g.plot.bottom + g.plot.top) / 2);
    expect(g.raw[1]?.y).toBeLessThan(g.wpm[1]?.y ?? 0);
  });

  it('marks seconds with errors below the plot', () => {
    expect(g.errors).toEqual([{ x: g.plot.right, count: 2 }]);
    expect(g.errorRowY).toBeGreaterThan(g.plot.bottom);
  });

  it('copes with no samples', () => {
    const empty = chartGeometry([], size);
    expect(empty.wpm).toEqual([]);
    expect(empty.yTicks.at(-1)?.value).toBe(10);
  });
});

describe('linePath and nearestIndex', () => {
  const points = [
    { x: 0, y: 5 },
    { x: 10.04, y: 2 },
    { x: 20, y: 3 },
  ];

  it('builds an SVG path', () => {
    expect(linePath(points)).toBe('M0.0,5.0L10.0,2.0L20.0,3.0');
    expect(linePath([])).toBe('');
  });

  it('finds the closest point horizontally', () => {
    expect(nearestIndex(points, 12)).toBe(1);
    expect(nearestIndex(points, 99)).toBe(2);
    expect(nearestIndex([], 5)).toBe(-1);
  });
});

describe('SpeedChart', () => {
  function setup(samples: SpeedSample[]) {
    const root = document.createElement('div');
    document.body.append(root);
    const chart = new SpeedChart(root);
    chart.render(samples);
    return root;
  }

  it('draws both lines, error marks, a legend and a data table', () => {
    const root = setup([sample(1, 40, 50, 1), sample(2, 60, 62), sample(3, 50, 90)]);
    expect(root.querySelector('.line.wpm')?.getAttribute('d')).toMatch(/^M/);
    expect(root.querySelector('.line.raw')).not.toBeNull();
    expect(root.querySelectorAll('.error-mark')).toHaveLength(1);
    expect(root.querySelector('.chart-legend')?.textContent).toBe('wpmraw×errors');
    expect(root.querySelectorAll('tbody tr')).toHaveLength(3);
    expect(root.querySelector('svg')?.getAttribute('aria-label')).toBe(
      'Speed over 3 seconds, peaking at 60 wpm, with 1 errors',
    );
  });

  it('labels line ends only when they are apart', () => {
    expect(setup([sample(1, 10, 100)]).querySelectorAll('.end-label')).toHaveLength(2);
    expect(setup([sample(1, 50, 51)]).querySelectorAll('.end-label')).toHaveLength(0);
  });

  it('describes an empty chart', () => {
    const root = setup([]);
    expect(root.querySelector('svg')?.getAttribute('aria-label')).toBe('No speed data');
  });

  it('shows the nearest second on hover and hides on leave', () => {
    const root = setup([sample(1, 40, 50), sample(2.5, 60, 70, 3)]);
    const hit = root.querySelector('.hit-area');
    const tooltip = root.querySelector<HTMLElement>('.chart-tooltip');
    hit?.dispatchEvent(new MouseEvent('pointermove', { clientX: 10_000 }));
    expect(tooltip?.hidden).toBe(false);
    expect(tooltip?.textContent).toBe('2.5swpm60raw70×errors3');
    expect(root.querySelector('.crosshair')?.getAttribute('visibility')).toBe('visible');

    hit?.dispatchEvent(new MouseEvent('pointerleave'));
    expect(tooltip?.hidden).toBe(true);
    expect(root.querySelector('.crosshair')?.getAttribute('visibility')).toBe('hidden');
  });

  it('hides the tooltip when there is nothing to point at', () => {
    const root = setup([]);
    root.querySelector('.hit-area')?.dispatchEvent(new MouseEvent('pointermove', { clientX: 5 }));
    expect(root.querySelector<HTMLElement>('.chart-tooltip')?.hidden).toBe(true);
  });

  it('redraws when its width changes', () => {
    let notify: ResizeObserverCallback = () => undefined;
    vi.stubGlobal(
      'ResizeObserver',
      class {
        constructor(cb: ResizeObserverCallback) {
          notify = cb;
        }
        observe(): void {
          /* no-op */
        }
      },
    );
    const width = vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockReturnValue(500);
    const root = setup([sample(1, 40)]);
    expect(root.querySelector('svg')?.getAttribute('width')).toBe('500');
    width.mockReturnValue(300);
    notify([], {} as ResizeObserver);
    expect(root.querySelector('svg')?.getAttribute('width')).toBe('300');
    vi.unstubAllGlobals();
  });
});
