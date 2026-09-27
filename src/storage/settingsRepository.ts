import { normalizeSettings, type TestSettings } from '../core/settings';
import { readJson, type KeyValueStore } from './keyValueStore';

const KEY = 'webtype:settings';

/** Persists the user's test configuration between visits. */
export class SettingsRepository {
  constructor(private readonly store: KeyValueStore) {}

  load(): TestSettings {
    return normalizeSettings(readJson(this.store, KEY));
  }

  save(settings: TestSettings): void {
    this.store.set(KEY, JSON.stringify(settings));
  }
}
