import { describe, expect, it } from 'vitest';
import { MemoryStore } from '../../src/storage/keyValueStore';
import { PersonalBestStore } from '../../src/storage/personalBests';

const result = (wpm: number) => ({ wpm, rawWpm: wpm + 5, accuracy: 97 });

describe('PersonalBestStore', () => {
  it('records the first result as a new best', () => {
    const bests = new PersonalBestStore(new MemoryStore(), () => 123);
    expect(bests.submit('time 30', result(60))).toEqual({ isNewBest: true, previous: null });
    expect(bests.get('time 30')).toEqual({ ...result(60), timestamp: 123 });
  });

  it('replaces the best only when beaten', () => {
    const bests = new PersonalBestStore(new MemoryStore(), () => 1);
    bests.submit('time 30', result(60));
    expect(bests.submit('time 30', result(60)).isNewBest).toBe(false);
    expect(bests.submit('time 30', result(50))).toMatchObject({
      isNewBest: false,
      previous: { wpm: 60 },
    });
    expect(bests.submit('time 30', result(70))).toMatchObject({
      isNewBest: true,
      previous: { wpm: 60 },
    });
    expect(bests.get('time 30')?.wpm).toBe(70);
  });

  it('keeps bests per label and persists them', () => {
    const store = new MemoryStore();
    new PersonalBestStore(store).submit('time 30', result(60));
    new PersonalBestStore(store).submit('words 25', result(80));
    const reloaded = new PersonalBestStore(store);
    expect([...reloaded.all().keys()]).toEqual(['time 30', 'words 25']);
    expect(reloaded.get('quote short')).toBeNull();
  });

  it('drops corrupt entries and survives corrupt storage', () => {
    const store = new MemoryStore();
    store.set(
      'webtype:personal-bests',
      JSON.stringify({ good: { ...result(50), timestamp: 1 }, bad: { wpm: 'fast' }, nil: null }),
    );
    expect([...new PersonalBestStore(store).all().keys()]).toEqual(['good']);
    store.set('webtype:personal-bests', '42');
    expect(new PersonalBestStore(store).all().size).toBe(0);
  });

  it('clears everything', () => {
    const bests = new PersonalBestStore(new MemoryStore());
    bests.submit('zen', result(10));
    bests.clear();
    expect(bests.all().size).toBe(0);
  });
});
