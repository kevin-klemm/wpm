/**
 * A source of uniformly distributed numbers in [0, 1), shaped like
 * `Math.random` so the two are interchangeable.
 */
export type Random = () => number;

/** The platform random number generator. */
export const systemRandom: Random = Math.random;

/**
 * A small, fast, deterministic generator (mulberry32). Tests use it so that
 * generated text is reproducible from a seed.
 */
export function seededRandom(seed: number): Random {
  let state = seed >>> 0;
  return () => {
    state = (state + 0x6d2b79f5) >>> 0;
    let t = state;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/** Returns an integer in [0, n). */
export function randomInt(rng: Random, n: number): number {
  return Math.floor(rng() * n);
}

/** Returns a random element of a non-empty list. */
export function pick<T>(rng: Random, items: readonly T[]): T {
  const item = items[randomInt(rng, items.length)];
  if (item === undefined) {
    throw new RangeError('cannot pick from an empty list');
  }
  return item;
}
