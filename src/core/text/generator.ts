import { pick, randomInt, type Random } from '../random';

/** Options that season plain words into harder text. */
export interface GeneratorOptions {
  readonly punctuation: boolean;
  readonly numbers: boolean;
}

/** Splits a newline-separated word list, dropping blank lines. */
export function parseWordList(raw: string): string[] {
  return raw
    .split(/\r?\n/)
    .map((w) => w.trim())
    .filter((w) => w.length > 0);
}

/**
 * Draws `count` words at random from `pool`.
 *
 * Consecutive duplicates are avoided, since a repeated word reads like a
 * rendering glitch mid-test.
 */
export function generateWords(
  pool: readonly string[],
  count: number,
  options: GeneratorOptions,
  rng: Random,
): string[] {
  if (count <= 0) return [];
  if (pool.length === 0) throw new RangeError('word pool is empty');

  const out: string[] = [];
  let previous = '';
  for (let i = 0; i < count; i++) {
    let word = pick(rng, pool);
    while (pool.length > 1 && word === previous) word = pick(rng, pool);
    previous = word;
    out.push(word);
  }

  if (options.numbers) applyNumbers(out, rng);
  if (options.punctuation) applyPunctuation(out, rng);
  return out;
}

/** Replaces roughly one word in ten with a number of one to four digits. */
export function applyNumbers(words: string[], rng: Random): void {
  for (let i = 0; i < words.length; i++) {
    if (rng() < 0.1) {
      const digits = 1 + randomInt(rng, 4);
      words[i] = String(randomInt(rng, 10 ** digits));
    }
  }
}

/**
 * Adds sentence punctuation, capitals and the occasional quoted or bracketed
 * word, in roughly the proportions that make a line read like prose rather
 * than a word salad. The text always ends with a sentence mark.
 */
export function applyPunctuation(words: string[], rng: Random): void {
  if (words.length === 0) return;
  let startSentence = true;
  const last = words.length - 1;

  for (let i = 0; i < words.length; i++) {
    let w = words[i] ?? '';
    if (startSentence) {
      w = capitalize(w);
      startSentence = false;
    }
    if (isNumeric(w) || i === last) {
      words[i] = w;
      continue;
    }

    const r = rng();
    if (r < 0.04) w = `"${w}"`;
    else if (r < 0.07) w = `(${w})`;
    else if (r < 0.1) w += "'s";
    else if (r < 0.14) w += ',';
    else if (r < 0.17) w += ';';
    else if (r < 0.19) w += ':';
    else if (r < 0.21) w += `-${words[i + 1] ?? ''}`;
    else if (r < 0.3) {
      w += sentenceEnd(rng);
      startSentence = true;
    }
    words[i] = w;
  }

  const final = words[last] ?? '';
  if (!/[.!?,;:]$/.test(final)) words[last] = `${final}.`;
}

function sentenceEnd(rng: Random): string {
  const r = randomInt(rng, 10);
  if (r === 0) return '!';
  if (r <= 2) return '?';
  return '.';
}

function isNumeric(s: string): boolean {
  return /^\d+$/.test(s);
}

/** Upper-cases the first letter, skipping any leading non-letters. */
export function capitalize(s: string): string {
  return s.replace(/\p{L}/u, (c) => c.toUpperCase());
}
