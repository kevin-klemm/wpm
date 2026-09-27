import {
  LANGUAGES,
  MODES,
  QUOTE_LENGTHS,
  TIME_PRESETS,
  WORD_PRESETS,
  usesGeneratedWords,
  type TestSettings,
} from '../core/settings';
import { el } from './dom';

type Listener = (settings: TestSettings) => void;

interface Option {
  readonly label: string;
  readonly active: boolean;
  readonly apply: (s: TestSettings) => TestSettings;
}

/**
 * The row of toggles above the test: modifiers, mode and the mode's length.
 * It owns no state; it renders the settings it is given and reports the
 * settings a click would produce.
 */
export class SettingsBar {
  private readonly listeners: Listener[] = [];
  private current: TestSettings | null = null;

  constructor(private readonly root: HTMLElement) {
    root.addEventListener('click', (e) => {
      const button = (e.target as Element).closest<HTMLButtonElement>('button[data-group]');
      if (!button || !this.current) return;
      // Leave focus on the page, not the button, so that the next space typed
      // goes to the test instead of pressing the button again.
      button.blur();
      const option = this.options(this.current)[button.dataset.group ?? '']?.[
        Number(button.dataset.index)
      ];
      if (option) this.emit(option.apply(this.current));
    });
  }

  onChange(listener: Listener): void {
    this.listeners.push(listener);
  }

  render(settings: TestSettings): void {
    this.current = settings;
    const groups = Object.entries(this.options(settings)).map(([name, options]) =>
      el(
        'div',
        { class: 'settings-group', role: 'group', 'aria-label': name },
        options.map((o, i) =>
          el('button', {
            type: 'button',
            class: o.active ? 'toggle active' : 'toggle',
            'aria-pressed': String(o.active),
            'data-group': name,
            'data-index': i,
            text: o.label,
          }),
        ),
      ),
    );
    this.root.replaceChildren(...groups);
  }

  private emit(settings: TestSettings): void {
    for (const l of this.listeners) l(settings);
  }

  /** The option groups to show for the current settings, in display order. */
  private options(s: TestSettings): Record<string, readonly Option[]> {
    const groups: Record<string, readonly Option[]> = {};
    if (usesGeneratedWords(s.mode)) {
      groups.modifiers = [
        {
          label: 'punctuation',
          active: s.punctuation,
          apply: (x) => ({ ...x, punctuation: !x.punctuation }),
        },
        { label: 'numbers', active: s.numbers, apply: (x) => ({ ...x, numbers: !x.numbers }) },
      ];
    }
    groups.mode = MODES.map((mode) => ({
      label: mode,
      active: s.mode === mode,
      apply: (x) => ({ ...x, mode }),
    }));
    switch (s.mode) {
      case 'time':
        groups.duration = TIME_PRESETS.map((seconds) => ({
          label: String(seconds),
          active: s.seconds === seconds,
          apply: (x) => ({ ...x, seconds }),
        }));
        break;
      case 'words':
        groups.length = WORD_PRESETS.map((wordCount) => ({
          label: String(wordCount),
          active: s.wordCount === wordCount,
          apply: (x) => ({ ...x, wordCount }),
        }));
        break;
      case 'quote':
        groups['quote length'] = QUOTE_LENGTHS.map((quoteLength) => ({
          label: quoteLength,
          active: s.quoteLength === quoteLength,
          apply: (x) => ({ ...x, quoteLength }),
        }));
        break;
      case 'zen':
        break;
    }
    if (usesGeneratedWords(s.mode)) {
      groups.language = LANGUAGES.map((language) => ({
        label: language === 'english1k' ? 'english 1k' : language,
        active: s.language === language,
        apply: (x) => ({ ...x, language }),
      }));
    }
    return groups;
  }
}
