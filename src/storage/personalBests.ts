import { readJson, type KeyValueStore } from './keyValueStore';

const KEY = 'webtype:personal-bests';

/** The best result recorded for one configuration. */
export interface PersonalBest {
  readonly wpm: number;
  readonly rawWpm: number;
  readonly accuracy: number;
  /** When the result was set, as epoch milliseconds. */
  readonly timestamp: number;
}

/** What happened when a result was offered as a personal best. */
export interface PersonalBestOutcome {
  readonly isNewBest: boolean;
  /** The best before this result, if there was one. */
  readonly previous: PersonalBest | null;
}

/** The fields a candidate must provide. */
export type PersonalBestCandidate = Omit<PersonalBest, 'timestamp'>;

function isPersonalBest(value: unknown): value is PersonalBest {
  if (typeof value !== 'object' || value === null) return false;
  const v = value as Record<string, unknown>;
  return ['wpm', 'rawWpm', 'accuracy', 'timestamp'].every(
    (k) => typeof v[k] === 'number' && Number.isFinite(v[k]),
  );
}

/**
 * Keeps the fastest net speed per configuration label, such as `time 30`.
 * Ties go to the earlier result.
 */
export class PersonalBestStore {
  constructor(
    private readonly store: KeyValueStore,
    private readonly now: () => number = Date.now,
  ) {}

  get(label: string): PersonalBest | null {
    return this.all().get(label) ?? null;
  }

  /** Records `candidate` under `label` if it beats the current best. */
  submit(label: string, candidate: PersonalBestCandidate): PersonalBestOutcome {
    const bests = this.all();
    const previous = bests.get(label) ?? null;
    const isNewBest = previous === null || candidate.wpm > previous.wpm;
    if (isNewBest) {
      bests.set(label, { ...candidate, timestamp: this.now() });
      this.store.set(KEY, JSON.stringify(Object.fromEntries(bests)));
    }
    return { isNewBest, previous };
  }

  /** Every recorded best, keyed by label. Corrupt entries are dropped. */
  all(): Map<string, PersonalBest> {
    const data = readJson(this.store, KEY);
    const out = new Map<string, PersonalBest>();
    if (typeof data === 'object' && data !== null) {
      for (const [label, best] of Object.entries(data)) {
        if (isPersonalBest(best)) out.set(label, best);
      }
    }
    return out;
  }

  clear(): void {
    this.store.remove(KEY);
  }
}
