import { describe, expect, it } from 'vitest';
import { DEFAULT_SETTINGS } from '../../src/core/settings';
import { MemoryStore } from '../../src/storage/keyValueStore';
import { SettingsRepository } from '../../src/storage/settingsRepository';
import { settings } from '../helpers';

describe('SettingsRepository', () => {
  it('loads defaults when nothing is saved', () => {
    expect(new SettingsRepository(new MemoryStore()).load()).toEqual(DEFAULT_SETTINGS);
  });

  it('round-trips saved settings', () => {
    const repo = new SettingsRepository(new MemoryStore());
    const s = settings({ mode: 'words', wordCount: 50, numbers: true });
    repo.save(s);
    expect(repo.load()).toEqual(s);
  });

  it('repairs corrupt data', () => {
    const store = new MemoryStore();
    store.set('webtype:settings', '{"mode":"sprint","seconds":60}');
    expect(new SettingsRepository(store).load()).toEqual({ ...DEFAULT_SETTINGS, seconds: 60 });
  });
});
