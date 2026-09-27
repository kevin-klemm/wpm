import type { Clock } from './clock';
import type { Random } from './random';
import { rulesFor } from './rules';
import type { Language, TestSettings } from './settings';
import { pickQuote, type Quote } from './text/quotes';
import {
  EmptySource,
  QuoteSource,
  RandomWordSource,
  ReplaySource,
  type TextSource,
} from './text/sources';
import { TypingTest } from './typingTest';

/** Where the words and quotes come from. */
export interface ContentProvider {
  words(language: Language): readonly string[];
  quotes(): readonly Quote[];
}

/** A test together with what it was built from. */
export interface PreparedTest {
  readonly settings: TestSettings;
  readonly test: TypingTest;
  /** The passage being typed, in quote mode. */
  readonly quote: Quote | null;
}

/** Builds typing tests from settings. */
export class TestFactory {
  constructor(
    private readonly content: ContentProvider,
    private readonly rng: Random,
    private readonly clock: Clock,
  ) {}

  /** A new test with freshly generated text. */
  create(settings: TestSettings): PreparedTest {
    if (settings.mode === 'quote') {
      const quote = pickQuote(this.content.quotes(), settings.quoteLength, this.rng);
      return this.build(settings, new QuoteSource(quote), quote);
    }
    return this.build(settings, this.wordSource(settings), null);
  }

  /** A new test over exactly the same text as `previous`. */
  repeat(previous: PreparedTest): PreparedTest {
    const { settings, test, quote } = previous;
    const continuation = settings.mode === 'time' ? this.wordSource(settings) : new EmptySource();
    const targets = test.isFreeform ? [] : test.targets;
    return this.build(settings, new ReplaySource(targets, continuation), quote);
  }

  private wordSource(settings: TestSettings): TextSource {
    switch (settings.mode) {
      case 'time':
      case 'words':
        return new RandomWordSource(
          this.content.words(settings.language),
          settings,
          this.rng,
          settings.mode === 'time' ? Infinity : settings.wordCount,
        );
      default:
        return new EmptySource();
    }
  }

  private build(settings: TestSettings, source: TextSource, quote: Quote | null): PreparedTest {
    return { settings, test: new TypingTest(rulesFor(settings), source, this.clock), quote };
  }
}
