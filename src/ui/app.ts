import type { PreparedTest, TestFactory } from '../core/factory';
import { settingsLabel, type TestSettings } from '../core/settings';
import type { TestStats } from '../core/typingTest';
import type { PersonalBestOutcome, PersonalBestStore } from '../storage/personalBests';
import type { SettingsRepository } from '../storage/settingsRepository';
import { counterText } from './format';
import { commandForKey, type Command } from './keyboard';
import type { ResultView } from './resultView';
import type { SettingsBar } from './settingsBar';
import type { StatusView } from './statusView';
import type { WordsView } from './wordsView';

/** Tests shorter than this are too short for their speed to mean anything. */
export const MIN_RECORDED_MS = 1000;

/** Calls a function repeatedly until stopped; injectable for tests. */
export interface Ticker {
  start(onTick: () => void): () => void;
}

/** Drives a callback from the display's refresh rate. */
export const animationFrameTicker: Ticker = {
  start(onTick) {
    let stopped = false;
    let handle = 0;
    const loop = () => {
      onTick();
      // onTick may itself have stopped the ticker; scheduling another frame
      // regardless would keep a finished test ticking.
      if (!stopped) handle = requestAnimationFrame(loop);
    };
    handle = requestAnimationFrame(loop);
    return () => {
      stopped = true;
      cancelAnimationFrame(handle);
    };
  },
};

export type Phase = 'test' | 'result';

/** Shows one screen and hides the other; also marks whether a test is running. */
export interface Screens {
  show(phase: Phase): void;
  setTyping(typing: boolean): void;
}

export interface AppDependencies {
  readonly factory: TestFactory;
  readonly settings: SettingsRepository;
  readonly bests: PersonalBestStore;
  readonly ticker: Ticker;
  readonly screens: Screens;
  readonly settingsBar: SettingsBar;
  readonly words: WordsView;
  readonly status: StatusView;
  readonly result: ResultView;
}

/**
 * Coordinates a session: turns key presses into commands for the current test,
 * keeps the views in step with it, and records the result when it ends.
 */
export class App {
  private settings: TestSettings;
  private current: PreparedTest;
  private phase: Phase = 'test';
  private stopTicker: (() => void) | null = null;

  constructor(private readonly deps: AppDependencies) {
    this.settings = deps.settings.load();
    this.current = deps.factory.create(this.settings);
    deps.settingsBar.onChange((s) => {
      this.changeSettings(s);
    });
    deps.result.onAction((action) => {
      if (action === 'next') this.newTest();
      else this.repeatTest();
    });
  }

  /** Shows the first test and starts listening to `target` for key presses. */
  mount(target: Pick<EventTarget, 'addEventListener'>): void {
    target.addEventListener('keydown', (e) => {
      this.onKeyDown(e as KeyboardEvent);
    });
    this.deps.settingsBar.render(this.settings);
    this.showTest(this.current);
  }

  /** The test in progress, exposed for inspection. */
  get test(): PreparedTest {
    return this.current;
  }

  get currentPhase(): Phase {
    return this.phase;
  }

  onKeyDown(e: KeyboardEvent): void {
    const command = commandForKey(e);
    if (!command) return;
    e.preventDefault();
    this.dispatch(command);
  }

  dispatch(command: Command): void {
    if (command.kind === 'restart') {
      this.newTest();
      return;
    }
    if (this.phase !== 'test') return;

    const { test } = this.current;
    switch (command.kind) {
      case 'type':
        test.type(command.char);
        break;
      case 'backspace':
        test.backspace();
        break;
      case 'deleteWord':
        test.deleteWord();
        break;
      case 'end':
        if (!test.isFreeform || !test.isStarted) {
          this.newTest();
          return;
        }
        test.finish();
        break;
    }
    this.afterInput();
  }

  changeSettings(settings: TestSettings): void {
    this.settings = settings;
    this.deps.settings.save(settings);
    this.deps.settingsBar.render(settings);
    this.newTest();
  }

  newTest(): void {
    this.showTest(this.deps.factory.create(this.settings));
  }

  repeatTest(): void {
    this.showTest(this.deps.factory.repeat(this.current));
  }

  private showTest(prepared: PreparedTest): void {
    this.stop();
    this.current = prepared;
    this.phase = 'test';
    this.deps.words.reset();
    this.deps.screens.show('test');
    this.deps.screens.setTyping(false);
    this.renderTest();
  }

  private afterInput(): void {
    if (this.phase !== 'test') return;
    const { test } = this.current;
    if (test.isFinished) {
      this.showResult();
      return;
    }
    if (test.isStarted && !this.stopTicker) {
      this.deps.screens.setTyping(true);
      this.stopTicker = this.deps.ticker.start(() => {
        this.onTick();
      });
    }
    this.renderTest();
  }

  private onTick(): void {
    if (this.phase !== 'test') return;
    const { test } = this.current;
    test.tick();
    if (test.isFinished) this.showResult();
    else this.renderStatus();
  }

  private renderTest(): void {
    const { test } = this.current;
    this.deps.words.render(test.wordList, test.index, test.isFreeform);
    this.deps.words.setIdle(!test.isStarted);
    this.renderStatus();
  }

  private renderStatus(): void {
    const { test } = this.current;
    this.deps.status.render({
      counter: counterText(test),
      liveWpm: test.isStarted ? test.liveWpm : null,
      progress: test.progress,
    });
  }

  private showResult(): void {
    this.stop();
    this.phase = 'result';
    const { settings, test, quote } = this.current;
    const stats = test.stats();
    const label = settingsLabel(settings);
    this.deps.result.render({
      label,
      stats,
      quote,
      personalBest: this.recordBest(label, stats),
    });
    this.deps.screens.setTyping(false);
    this.deps.screens.show('result');
  }

  /** Offers the result as a personal best, if it is the kind that counts. */
  private recordBest(label: string, stats: TestStats): PersonalBestOutcome | null {
    if (this.current.test.isFreeform || stats.durationMs < MIN_RECORDED_MS) return null;
    return this.deps.bests.submit(label, {
      wpm: stats.wpm,
      rawWpm: stats.rawWpm,
      accuracy: stats.accuracy,
    });
  }

  private stop(): void {
    this.stopTicker?.();
    this.stopTicker = null;
  }
}
