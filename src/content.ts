import type { ContentProvider } from './core/factory';
import type { Language } from './core/settings';
import { parseWordList } from './core/text/generator';
import { parseQuotes, type Quote } from './core/text/quotes';
import english from './data/english.txt?raw';
import english1k from './data/english1k.txt?raw';
import quotesJson from './data/quotes.json';

const rawLists: Record<Language, string> = { english, english1k };

/** The word lists and quotes bundled with the app, parsed on first use. */
export class BundledContent implements ContentProvider {
  private readonly lists = new Map<Language, readonly string[]>();
  private quoteList: readonly Quote[] | null = null;

  words(language: Language): readonly string[] {
    let list = this.lists.get(language);
    if (!list) {
      list = parseWordList(rawLists[language]);
      this.lists.set(language, list);
    }
    return list;
  }

  quotes(): readonly Quote[] {
    this.quoteList ??= parseQuotes(quotesJson);
    return this.quoteList;
  }
}
