/** How a test is bounded. */
export type ModeName = 'time' | 'words' | 'quote' | 'zen';

/** Quote length categories, by character count. */
export type QuoteLength = 'short' | 'medium' | 'long' | 'all';

/** The built-in word lists. */
export type Language = 'english' | 'english1k';

export const MODES: readonly ModeName[] = ['time', 'words', 'quote', 'zen'];
export const TIME_PRESETS: readonly number[] = [15, 30, 60, 120];
export const WORD_PRESETS: readonly number[] = [10, 25, 50, 100];
export const QUOTE_LENGTHS: readonly QuoteLength[] = ['short', 'medium', 'long', 'all'];
export const LANGUAGES: readonly Language[] = ['english', 'english1k'];

/** Everything needed to generate a test. */
export interface TestSettings {
  readonly mode: ModeName;
  /** Duration of a time-mode test. */
  readonly seconds: number;
  /** Length of a words-mode test. */
  readonly wordCount: number;
  readonly quoteLength: QuoteLength;
  readonly language: Language;
  /** Adds sentence punctuation and capitals to generated words. */
  readonly punctuation: boolean;
  /** Replaces some generated words with numbers. */
  readonly numbers: boolean;
}

export const DEFAULT_SETTINGS: TestSettings = {
  mode: 'time',
  seconds: 30,
  wordCount: 25,
  quoteLength: 'medium',
  language: 'english',
  punctuation: false,
  numbers: false,
};

function oneOf<T>(allowed: readonly T[], value: unknown, fallback: T): T {
  return allowed.includes(value as T) ? (value as T) : fallback;
}

function positiveInt(value: unknown, fallback: number, max: number): number {
  return typeof value === 'number' && Number.isInteger(value) && value > 0 && value <= max
    ? value
    : fallback;
}

function bool(value: unknown, fallback: boolean): boolean {
  return typeof value === 'boolean' ? value : fallback;
}

/**
 * Coerces untrusted input, such as settings read back from storage, into a
 * valid {@link TestSettings}. Anything missing or malformed takes its default.
 */
export function normalizeSettings(input: unknown): TestSettings {
  const raw = (typeof input === 'object' && input !== null ? input : {}) as Record<string, unknown>;
  const d = DEFAULT_SETTINGS;
  return {
    mode: oneOf(MODES, raw.mode, d.mode),
    seconds: positiveInt(raw.seconds, d.seconds, 3600),
    wordCount: positiveInt(raw.wordCount, d.wordCount, 1000),
    quoteLength: oneOf(QUOTE_LENGTHS, raw.quoteLength, d.quoteLength),
    language: oneOf(LANGUAGES, raw.language, d.language),
    punctuation: bool(raw.punctuation, d.punctuation),
    numbers: bool(raw.numbers, d.numbers),
  };
}

/** Whether the punctuation and numbers options affect this mode's text. */
export function usesGeneratedWords(mode: ModeName): boolean {
  return mode === 'time' || mode === 'words';
}

/**
 * The short description of a configuration shown in the UI and used to group
 * personal bests, for example `time 30` or `words 50 punctuation`.
 */
export function settingsLabel(s: TestSettings): string {
  const parts: string[] = [];
  switch (s.mode) {
    case 'time':
      parts.push('time', String(s.seconds));
      break;
    case 'words':
      parts.push('words', String(s.wordCount));
      break;
    case 'quote':
      parts.push('quote', s.quoteLength);
      break;
    case 'zen':
      parts.push('zen');
      break;
  }
  if (usesGeneratedWords(s.mode)) {
    if (s.language !== DEFAULT_SETTINGS.language) parts.push(s.language);
    if (s.punctuation) parts.push('punctuation');
    if (s.numbers) parts.push('numbers');
  }
  return parts.join(' ');
}
