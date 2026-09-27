import { describe, expect, it } from 'vitest';
import { MemoryStore, readJson, WebStorageStore } from '../../src/storage/keyValueStore';

describe('MemoryStore', () => {
  it('stores, reads and removes strings', () => {
    const s = new MemoryStore();
    expect(s.get('k')).toBeNull();
    s.set('k', 'v');
    expect(s.get('k')).toBe('v');
    s.remove('k');
    expect(s.get('k')).toBeNull();
  });
});

describe('WebStorageStore', () => {
  it('passes through to Web Storage', () => {
    localStorage.clear();
    const s = new WebStorageStore(() => localStorage);
    s.set('k', 'v');
    expect(localStorage.getItem('k')).toBe('v');
    expect(s.get('k')).toBe('v');
    s.remove('k');
    expect(localStorage.getItem('k')).toBeNull();
  });

  it('swallows storage failures', () => {
    const s = new WebStorageStore(() => {
      throw new DOMException('blocked', 'SecurityError');
    });
    expect(s.get('k')).toBeNull();
    expect(() => {
      s.set('k', 'v');
    }).not.toThrow();
    expect(() => {
      s.remove('k');
    }).not.toThrow();
  });
});

describe('readJson', () => {
  it('parses stored JSON and tolerates junk', () => {
    const s = new MemoryStore();
    expect(readJson(s, 'k')).toBeUndefined();
    s.set('k', '{"a":1}');
    expect(readJson(s, 'k')).toEqual({ a: 1 });
    s.set('k', '{nope');
    expect(readJson(s, 'k')).toBeUndefined();
  });
});
