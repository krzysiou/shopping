import { describe, expect, it } from 'vitest';

import { createResultCache } from '@/utils/result-cache';

describe('result cache', () => {
  it('remembers results by key', () => {
    const cache = createResultCache(3);
    expect(cache.has('a')).toBe(false);
    cache.set('a', { value: 1 });
    expect(cache.has('a')).toBe(true);
    expect(cache.get<{ value: number }>('a')).toEqual({ value: 1 });
    expect(cache.get('missing')).toBeUndefined();
  });

  it('drops the least recently stored result beyond its limit', () => {
    const cache = createResultCache(2);
    cache.set('a', 1);
    cache.set('b', 2);
    cache.set('a', 10);
    cache.set('c', 3);
    expect(cache.has('b')).toBe(false);
    expect(cache.get('a')).toBe(10);
    expect(cache.get('c')).toBe(3);
  });
});
