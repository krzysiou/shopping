import { describe, expect, it } from 'vitest';

import { findByPrefix, placeList } from '@/utils/dropdown';

const viewport = { width: 1000, height: 700 };
const box = (left: number, top: number) => ({ left, right: left + 150, top, bottom: top + 34 });

describe('placeList', () => {
  it('opens below when there is room', () => {
    const placement = placeList(box(100, 100), viewport, 5);
    expect(placement.above).toBe(false);
    expect(placement.alignRight).toBe(false);
  });

  it('opens above when the bottom is cramped and the top is roomier', () => {
    expect(placeList(box(100, 600), viewport, 12).above).toBe(true);
  });

  it('stays below when both sides are cramped but below is bigger', () => {
    expect(placeList(box(100, 20), { width: 1000, height: 200 }, 12).above).toBe(false);
  });

  it('anchors to the right edge for triggers in the right half', () => {
    expect(placeList(box(800, 100), viewport, 3).alignRight).toBe(true);
  });

  it('never grows past the limit or the available room', () => {
    expect(placeList(box(100, 100), viewport, 100).maxHeight).toBe(320);
    expect(placeList(box(100, 100), { width: 1000, height: 260 }, 100).maxHeight).toBeLessThan(150);
  });
});

describe('findByPrefix', () => {
  const labels = ['All types', 'Expenses', 'Income', 'Internal'];

  it('finds the first label starting with what was typed', () => {
    expect(findByPrefix(labels, 'inc', 0)).toBe(2);
    expect(findByPrefix(labels, 'EXP', 0)).toBe(1);
  });

  it('wraps around the list', () => {
    expect(findByPrefix(labels, 'all', 3)).toBe(0);
  });

  it('cycles when the same letter is repeated', () => {
    expect(findByPrefix(labels, 'i', 1)).toBe(2);
    expect(findByPrefix(labels, 'ii', 2)).toBe(3);
  });

  it('returns -1 when nothing matches', () => {
    expect(findByPrefix(labels, 'zzz', 0)).toBe(-1);
    expect(findByPrefix(labels, '', 0)).toBe(-1);
    expect(findByPrefix([], 'a', 0)).toBe(-1);
  });
});
