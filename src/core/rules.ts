import type { TestSettings } from './settings';

/**
 * The behaviour that distinguishes one mode from another, expressed as data
 * so the engine never has to branch on a mode's name.
 */
export interface ModeRules {
  /** How long the test runs, or `null` for a test with no time limit. */
  readonly timeLimitMs: number | null;
  /** Whether typing the last word of the text ends the test. */
  readonly endsWithText: boolean;
  /** Free typing with no target text: every keystroke counts as correct. */
  readonly freeform: boolean;
}

/** Derives the engine rules for a configuration. */
export function rulesFor(settings: TestSettings): ModeRules {
  switch (settings.mode) {
    case 'time':
      return { timeLimitMs: settings.seconds * 1000, endsWithText: false, freeform: false };
    case 'words':
    case 'quote':
      return { timeLimitMs: null, endsWithText: true, freeform: false };
    case 'zen':
      return { timeLimitMs: null, endsWithText: false, freeform: true };
  }
}
