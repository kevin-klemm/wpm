import type { SpeedSample } from '../core/sampler';
import { el, svg } from './dom';
import { whole } from './format';

export interface ChartSize {
  readonly width: number;
  readonly height: number;
}

export interface Point {
  readonly x: number;
  readonly y: number;
}

export interface Tick {
  readonly value: number;
  /** Position along the tick's axis, in pixels. */
  readonly at: number;
}

/** Everything needed to draw the speed chart, in pixel coordinates. */
export interface ChartGeometry {
  readonly plot: {
    readonly left: number;
    readonly right: number;
    readonly top: number;
    readonly bottom: number;
  };
  /** Vertical centre of the strip below the plot where errors are marked. */
  readonly errorRowY: number;
  readonly wpm: readonly Point[];
  readonly raw: readonly Point[];
  readonly errors: readonly { readonly x: number; readonly count: number }[];
  readonly xTicks: readonly Tick[];
  readonly yTicks: readonly Tick[];
}

/** Space around the plot for axis labels, end labels and the error row. */
export const CHART_MARGIN = { top: 12, right: 44, bottom: 48, left: 40 } as const;
const ERROR_ROW_OFFSET = 18;

/**
 * Picks a round step (1, 2 or 5 times a power of ten) that splits `max` into
 * roughly `target` intervals.
 */
export function niceStep(max: number, target: number): number {
  if (max <= 0) return 1;
  const rough = max / target;
  const magnitude = 10 ** Math.floor(Math.log10(rough));
  const residual = rough / magnitude;
  const factor = residual <= 1 ? 1 : residual <= 2 ? 2 : residual <= 5 ? 5 : 10;
  return Math.max(1, factor * magnitude);
}

/** Tick values from 0 to `max` inclusive, every `step`. */
export function ticks(max: number, step: number): number[] {
  const out: number[] = [];
  for (let v = 0; v <= max + 1e-9; v += step) out.push(v);
  return out;
}

/**
 * Lays out the chart: time along the bottom from zero to the last sample,
 * speed up the side from zero to a round number above the fastest sample.
 * Both speed series share the one axis.
 */
export function chartGeometry(samples: readonly SpeedSample[], size: ChartSize): ChartGeometry {
  const plot = {
    left: CHART_MARGIN.left,
    right: size.width - CHART_MARGIN.right,
    top: CHART_MARGIN.top,
    bottom: size.height - CHART_MARGIN.bottom,
  };
  const maxSecond = Math.max(1, ...samples.map((s) => s.second));
  const peak = Math.max(10, ...samples.flatMap((s) => [s.wpm, s.raw]));
  const yStep = niceStep(peak, 4);
  const yMax = Math.ceil(peak / yStep) * yStep;
  const xStep = niceStep(maxSecond, 6);

  const x = (second: number) => plot.left + (second / maxSecond) * (plot.right - plot.left);
  const y = (speed: number) => plot.bottom - (speed / yMax) * (plot.bottom - plot.top);

  return {
    plot,
    errorRowY: plot.bottom + ERROR_ROW_OFFSET,
    wpm: samples.map((s) => ({ x: x(s.second), y: y(s.wpm) })),
    raw: samples.map((s) => ({ x: x(s.second), y: y(s.raw) })),
    errors: samples.filter((s) => s.errors > 0).map((s) => ({ x: x(s.second), count: s.errors })),
    xTicks: ticks(Math.floor(maxSecond), xStep).map((value) => ({ value, at: x(value) })),
    yTicks: ticks(yMax, yStep).map((value) => ({ value, at: y(value) })),
  };
}

/** An SVG path through the points. */
export function linePath(points: readonly Point[]): string {
  return points.map((p, i) => `${i === 0 ? 'M' : 'L'}${p.x.toFixed(1)},${p.y.toFixed(1)}`).join('');
}

/** Index of the sample nearest to a horizontal pixel position. */
export function nearestIndex(points: readonly Point[], px: number): number {
  let best = -1;
  let bestDistance = Infinity;
  points.forEach((p, i) => {
    const d = Math.abs(p.x - px);
    if (d < bestDistance) {
      best = i;
      bestDistance = d;
    }
  });
  return best;
}

/** End labels closer together than this are dropped in favour of the legend. */
const MIN_LABEL_GAP = 14;
const DEFAULT_WIDTH = 720;
const HEIGHT = 220;

/**
 * The per-second speed chart on the results screen: net and raw speed as two
 * lines on one axis, a row of markers for seconds with errors, a hover
 * crosshair with the exact numbers, and a table with the same data.
 */
export class SpeedChart {
  private samples: readonly SpeedSample[] = [];
  private readonly figure: HTMLElement;
  private readonly tooltip: HTMLElement;
  private readonly tableHost: HTMLElement;

  constructor(private readonly root: HTMLElement) {
    this.figure = el('div', { class: 'chart-figure' });
    this.tooltip = el('div', { class: 'chart-tooltip', role: 'status', hidden: true });
    this.tableHost = el('div');
    root.replaceChildren(
      legend(),
      el('div', { class: 'chart-frame' }, [this.figure, this.tooltip]),
      this.tableHost,
    );
    if (typeof ResizeObserver !== 'undefined') {
      let lastWidth = 0;
      new ResizeObserver(() => {
        const width = this.width();
        if (width !== lastWidth && this.samples.length > 0) {
          lastWidth = width;
          this.draw();
        }
      }).observe(root);
    }
  }

  render(samples: readonly SpeedSample[]): void {
    this.samples = samples;
    this.draw();
    this.tableHost.replaceChildren(dataTable(samples));
  }

  private width(): number {
    return this.root.clientWidth || DEFAULT_WIDTH;
  }

  private draw(): void {
    const size = { width: this.width(), height: HEIGHT };
    const g = chartGeometry(this.samples, size);
    const { plot } = g;

    const grid = g.yTicks.map((t) =>
      svg('g', { class: 'tick' }, [
        svg('line', { class: 'grid', x1: plot.left, x2: plot.right, y1: t.at, y2: t.at }),
        svg(
          'text',
          {
            class: 'axis-label',
            x: plot.left - 8,
            y: t.at,
            'text-anchor': 'end',
            'dominant-baseline': 'middle',
          },
          [whole(t.value)],
        ),
      ]),
    );
    const xLabels = g.xTicks.map((t) =>
      svg('text', { class: 'axis-label', x: t.at, y: size.height - 6, 'text-anchor': 'middle' }, [
        whole(t.value),
      ]),
    );
    const errors = g.errors.map((e) =>
      svg(
        'text',
        {
          class: 'error-mark',
          x: e.x,
          y: g.errorRowY,
          'text-anchor': 'middle',
          'dominant-baseline': 'middle',
        },
        ['×'],
      ),
    );

    const crosshair = svg('line', {
      class: 'crosshair',
      y1: plot.top,
      y2: plot.bottom,
      visibility: 'hidden',
    });
    const hoverDots = ['wpm', 'raw'].map((series) =>
      svg('circle', { class: `dot ${series}`, r: 4, visibility: 'hidden' }),
    );
    const hitArea = svg('rect', {
      class: 'hit-area',
      x: plot.left,
      y: plot.top,
      width: Math.max(0, plot.right - plot.left),
      height: Math.max(0, g.errorRowY + 10 - plot.top),
    });

    const chart = svg(
      'svg',
      {
        class: 'chart',
        width: size.width,
        height: size.height,
        viewBox: `0 0 ${size.width} ${size.height}`,
        role: 'img',
        'aria-label': summary(this.samples),
      },
      [
        ...grid,
        svg('line', {
          class: 'baseline',
          x1: plot.left,
          x2: plot.right,
          y1: plot.bottom,
          y2: plot.bottom,
        }),
        svg(
          'text',
          {
            class: 'axis-label',
            x: plot.left - 8,
            y: g.errorRowY,
            'text-anchor': 'end',
            'dominant-baseline': 'middle',
          },
          ['err'],
        ),
        ...errors,
        ...xLabels,
        svg('path', { class: 'line raw', d: linePath(g.raw) }),
        svg('path', { class: 'line wpm', d: linePath(g.wpm) }),
        ...endMarkers(g),
        crosshair,
        ...hoverDots,
        hitArea,
      ],
    );

    const hide = () => {
      crosshair.setAttribute('visibility', 'hidden');
      for (const d of hoverDots) d.setAttribute('visibility', 'hidden');
      this.tooltip.hidden = true;
    };
    hitArea.addEventListener('pointerleave', hide);
    hitArea.addEventListener('pointermove', (e) => {
      const box = chart.getBoundingClientRect();
      const i = nearestIndex(g.wpm, e.clientX - box.left);
      const sample = this.samples[i];
      const w = g.wpm[i];
      const r = g.raw[i];
      if (!sample || !w || !r) {
        hide();
        return;
      }
      crosshair.setAttribute('x1', String(w.x));
      crosshair.setAttribute('x2', String(w.x));
      crosshair.setAttribute('visibility', 'visible');
      [w, r].forEach((p, k) => {
        hoverDots[k]?.setAttribute('cx', String(p.x));
        hoverDots[k]?.setAttribute('cy', String(p.y));
        hoverDots[k]?.setAttribute('visibility', 'visible');
      });
      this.tooltip.replaceChildren(...tooltipRows(sample));
      this.tooltip.hidden = false;
      const flip = w.x > size.width / 2;
      this.tooltip.style.left = `${flip ? w.x - 12 : w.x + 12}px`;
      this.tooltip.style.transform = flip ? 'translateX(-100%)' : 'none';
    });

    this.figure.replaceChildren(chart);
  }
}

/** Dots and direct labels at the end of each line, when they do not collide. */
function endMarkers(g: ChartGeometry): SVGElement[] {
  const w = g.wpm[g.wpm.length - 1];
  const r = g.raw[g.raw.length - 1];
  if (!w || !r) return [];
  const out: SVGElement[] = [
    svg('circle', { class: 'dot raw', cx: r.x, cy: r.y, r: 4 }),
    svg('circle', { class: 'dot wpm', cx: w.x, cy: w.y, r: 4 }),
  ];
  if (Math.abs(w.y - r.y) >= MIN_LABEL_GAP) {
    out.push(
      svg('text', { class: 'end-label', x: w.x + 8, y: w.y, 'dominant-baseline': 'middle' }, [
        'wpm',
      ]),
      svg('text', { class: 'end-label', x: r.x + 8, y: r.y, 'dominant-baseline': 'middle' }, [
        'raw',
      ]),
    );
  }
  return out;
}

function legend(): HTMLElement {
  const item = (cls: string, label: string) =>
    el('span', { class: 'legend-item' }, [
      el('span', { class: `key ${cls}`, 'aria-hidden': 'true' }),
      label,
    ]);
  return el('div', { class: 'chart-legend' }, [
    item('line-key wpm', 'wpm'),
    item('line-key raw', 'raw'),
    el('span', { class: 'legend-item' }, [
      el('span', { class: 'key error-key', 'aria-hidden': 'true', text: '×' }),
      'errors',
    ]),
  ]);
}

function tooltipRows(s: SpeedSample): HTMLElement[] {
  const row = (key: string, label: string, value: string) =>
    el('div', { class: 'tooltip-row' }, [
      el('span', {
        class: `key ${key}`,
        'aria-hidden': 'true',
        text: key === 'error-key' ? '×' : '',
      }),
      el('span', { class: 'tooltip-label', text: label }),
      el('span', { class: 'tooltip-value', text: value }),
    ]);
  return [
    el('div', { class: 'tooltip-title', text: `${s.second.toFixed(s.second % 1 === 0 ? 0 : 1)}s` }),
    row('line-key wpm', 'wpm', whole(s.wpm)),
    row('line-key raw', 'raw', whole(s.raw)),
    row('error-key', 'errors', String(s.errors)),
  ];
}

function dataTable(samples: readonly SpeedSample[]): HTMLElement {
  const header = el(
    'tr',
    {},
    ['second', 'wpm', 'raw', 'errors'].map((h) => el('th', { scope: 'col', text: h })),
  );
  const rows = samples.map((s) =>
    el(
      'tr',
      {},
      [
        s.second.toFixed(s.second % 1 === 0 ? 0 : 1),
        whole(s.wpm),
        whole(s.raw),
        String(s.errors),
      ].map((v) => el('td', { text: v })),
    ),
  );
  return el('details', { class: 'chart-table' }, [
    el('summary', { text: 'per-second data' }),
    el('table', {}, [el('thead', {}, [header]), el('tbody', {}, rows)]),
  ]);
}

function summary(samples: readonly SpeedSample[]): string {
  if (samples.length === 0) return 'No speed data';
  const peak = Math.max(...samples.map((s) => s.wpm));
  const errors = samples.reduce((n, s) => n + s.errors, 0);
  return `Speed over ${samples.length} seconds, peaking at ${whole(peak)} wpm, with ${errors} errors`;
}
