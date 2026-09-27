/** A monotonic millisecond clock, injectable so timing can be tested. */
export interface Clock {
  now(): number;
}

/** The browser's high-resolution monotonic clock. */
export const systemClock: Clock = {
  now: () => performance.now(),
};
