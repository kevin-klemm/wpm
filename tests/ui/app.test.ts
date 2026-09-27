import { afterEach, describe, expect, it, vi } from 'vitest';
import { TestFactory } from '../../src/core/factory';
import { seededRandom } from '../../src/core/random';
import type { TestSettings } from '../../src/core/settings';
import { MemoryStore } from '../../src/storage/keyValueStore';
import { PersonalBestStore } from '../../src/storage/personalBests';
import { SettingsRepository } from '../../src/storage/settingsRepository';
import { animationFrameTicker, App, type Phase, type Ticker } from '../../src/ui/app';
import { ResultView } from '../../src/ui/resultView';
import { SettingsBar } from '../../src/ui/settingsBar';
import { StatusView } from '../../src/ui/statusView';
import { WordsView } from '../../src/ui/wordsView';
import { ManualClock, settings, TEST_CONTENT } from '../helpers';

/** A ticker driven by hand. */
class ManualTicker implements Ticker {
  private callback: (() => void) | null = null;

  get running(): boolean {
    return this.callback !== null;
  }

  start(onTick: () => void): () => void {
    this.callback = onTick;
    return () => {
      this.callback = null;
    };
  }

  tick(): void {
    this.callback?.();
  }
}

function setup(initial: Partial<TestSettings> = { mode: 'words', wordCount: 3 }) {
  const clock = new ManualClock();
  const ticker = new ManualTicker();
  const store = new MemoryStore();
  const repo = new SettingsRepository(store);
  repo.save(settings(initial));
  const bests = new PersonalBestStore(store, () => 0);
  const root = document.createElement('div');
  const parts = {
    settings: document.createElement('nav'),
    words: document.createElement('div'),
    status: document.createElement('div'),
    result: document.createElement('section'),
  };
  root.append(...Object.values(parts));
  let phase: Phase = 'test';
  let typing = false;
  const app = new App({
    factory: new TestFactory(TEST_CONTENT, seededRandom(4), clock),
    settings: repo,
    bests,
    ticker,
    screens: {
      show: (p) => {
        phase = p;
      },
      setTyping: (t) => {
        typing = t;
      },
    },
    settingsBar: new SettingsBar(parts.settings),
    words: new WordsView(parts.words),
    status: new StatusView(parts.status),
    result: new ResultView(parts.result),
  });
  const target = new EventTarget();
  app.mount(target);

  const press = (key: string, mods: Partial<KeyboardEventInit> = {}) => {
    const e = new KeyboardEvent('keydown', { key, cancelable: true, ...mods });
    target.dispatchEvent(e);
    return e;
  };
  const typeText = (text: string) => {
    for (const c of text) press(c);
  };
  const targets = () => app.test.test.targets;
  return {
    app,
    clock,
    ticker,
    repo,
    bests,
    parts,
    press,
    typeText,
    targets,
    phase: () => phase,
    typing: () => typing,
  };
}

afterEach(() => {
  vi.restoreAllMocks();
});

describe('App', () => {
  it('renders the first test from saved settings', () => {
    const { parts, targets, phase } = setup();
    expect(phase()).toBe('test');
    expect(parts.words.querySelectorAll('.word')).toHaveLength(3);
    expect(parts.words.querySelector('.word')?.textContent).toBe(targets()[0]);
    expect(parts.status.querySelector('.counter')?.textContent).toBe('0/3');
    expect(parts.settings.querySelector('.active')?.textContent).toBe('words');
  });

  it('runs a test from keystrokes to results and records a personal best', () => {
    const { clock, press, typeText, targets, phase, parts, bests, typing, ticker } = setup();
    const [a, b, c] = targets();
    typeText(`${a} `);
    expect(typing()).toBe(true);
    expect(ticker.running).toBe(true);
    clock.advance(3_000);
    ticker.tick();
    typeText(`${b} ${c?.slice(0, -1)}`);
    press(c?.slice(-1) ?? '');

    expect(phase()).toBe('result');
    expect(typing()).toBe(false);
    expect(ticker.running).toBe(false);
    expect(parts.result.querySelector('.pb.new')).not.toBeNull();
    expect(bests.get('words 3')?.wpm).toBeGreaterThan(0);
  });

  it('prevents the browser default only for handled keys', () => {
    const { press } = setup();
    expect(press('Tab').defaultPrevented).toBe(true);
    expect(press('r', { metaKey: true }).defaultPrevented).toBe(false);
  });

  it('handles backspace and delete-word', () => {
    const { app, typeText, press } = setup();
    typeText('xy');
    press('Backspace');
    expect(app.test.test.wordList[0]?.typed).toBe('x');
    typeText('z');
    press('Backspace', { altKey: true });
    expect(app.test.test.wordList[0]?.typed).toBe('');
  });

  it('restarts with new text on tab', () => {
    const { app, press } = setup();
    const before = app.test;
    press('a');
    press('Tab');
    expect(app.test).not.toBe(before);
    expect(app.test.test.isStarted).toBe(false);
  });

  it('finishes a timed test from the ticker', () => {
    const { clock, ticker, press, phase, parts } = setup({ mode: 'time', seconds: 15 });
    press('a');
    clock.advance(5_000);
    ticker.tick();
    expect(parts.status.querySelector('.counter')?.textContent).toBe('10');
    expect(phase()).toBe('test');
    clock.advance(10_000);
    ticker.tick();
    expect(phase()).toBe('result');
  });

  it('ignores typing on the results screen but restarts on tab', () => {
    const { app, typeText, targets, press, phase } = setup({ mode: 'words', wordCount: 1 });
    typeText(targets()[0] ?? '');
    expect(phase()).toBe('result');
    const finished = app.test;
    press('a');
    expect(app.test).toBe(finished);
    press('Tab');
    expect(phase()).toBe('test');
  });

  it('ends zen on escape without recording a best', () => {
    const { clock, typeText, press, phase, bests, parts } = setup({ mode: 'zen' });
    typeText('free words ');
    clock.advance(5_000);
    press('Escape');
    expect(phase()).toBe('result');
    expect(bests.all().size).toBe(0);
    expect(parts.result.querySelector('.pb')).toBeNull();
  });

  it('restarts on escape outside a running zen session', () => {
    const { app, press } = setup();
    const before = app.test;
    press('Escape');
    expect(app.test).not.toBe(before);
  });

  it('does not record tests shorter than a second', () => {
    const { typeText, targets, bests, phase } = setup({ mode: 'words', wordCount: 1 });
    typeText(targets()[0] ?? '');
    expect(phase()).toBe('result');
    expect(bests.all().size).toBe(0);
  });

  it('saves settings changes and starts a matching test', () => {
    const { parts, repo, app } = setup();
    [...parts.settings.querySelectorAll('button')].find((b) => b.textContent === 'time')?.click();
    expect(repo.load().mode).toBe('time');
    expect(app.test.settings.mode).toBe('time');
    expect(parts.settings.querySelector('[aria-pressed="true"]')?.textContent).toBe('time');
  });

  it('repeats a test or moves on from the results screen', () => {
    const { app, typeText, targets, parts, phase } = setup({ mode: 'words', wordCount: 2 });
    const text = targets();
    typeText(text.join(' '));
    expect(phase()).toBe('result');
    parts.result.querySelector<HTMLButtonElement>('[data-action="repeat"]')?.click();
    expect(phase()).toBe('test');
    expect(app.test.test.targets).toEqual(text);

    typeText(text.join(' '));
    parts.result.querySelector<HTMLButtonElement>('[data-action="next"]')?.click();
    expect(phase()).toBe('test');
    expect(app.currentPhase).toBe('test');
  });
});

describe('animationFrameTicker', () => {
  it('ticks every frame until stopped, even when stopped from inside a tick', () => {
    const frames: FrameRequestCallback[] = [];
    vi.stubGlobal('requestAnimationFrame', (cb: FrameRequestCallback) => frames.push(cb));
    const cancel = vi.fn();
    vi.stubGlobal('cancelAnimationFrame', cancel);

    let ticks = 0;
    let stop: () => void = () => undefined;
    stop = animationFrameTicker.start(() => {
      ticks++;
      if (ticks === 2) stop();
    });
    const runFrame = () => frames.shift()?.(0);

    runFrame();
    runFrame();
    runFrame();
    expect(ticks).toBe(2);
    expect(frames).toHaveLength(0);
    expect(cancel).toHaveBeenCalled();
    vi.unstubAllGlobals();
  });
});
