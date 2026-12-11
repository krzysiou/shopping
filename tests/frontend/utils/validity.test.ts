import { describe, expect, it } from 'vitest';

import { weekDate } from '../../../src/utils/dates';
import { isOneDay, validityOf } from '../../../src/utils/validity';

const saturday = new Date(2026, 11, 5, 23, 30);

describe('validity', () => {
  it('tells an offer for one day apart', () => {
    expect(validityOf('2026-12-05', '2026-12-05', saturday)?.kind).toBe('today');
    expect(validityOf('2026-12-06', '2026-12-06', saturday)).toEqual({ kind: 'tomorrow', date: '2026-12-06' });
    expect(validityOf('2026-12-07', '2026-12-07', saturday)?.kind).toBe('day');
    expect(validityOf('2026-12-04', '2026-12-04', saturday)?.kind).toBe('ended');
    expect(isOneDay(validityOf('2026-12-06', '2026-12-06', saturday))).toBe(true);
    expect(weekDate('2026-12-06', 'en-GB')).toBe('Sun 6 Dec');
  });

  it('says when a longer offer starts or ends', () => {
    expect(validityOf('2026-12-07', '2026-12-09', saturday)).toEqual({ kind: 'from', date: '2026-12-07' });
    expect(validityOf('2026-12-03', '2026-12-09', saturday)).toEqual({ kind: 'until', date: '2026-12-09' });
    expect(validityOf('2026-11-30', '2026-12-04', saturday)?.kind).toBe('ended');
    expect(validityOf(null, null, saturday)).toBeNull();
    expect(isOneDay(validityOf('2026-12-03', '2026-12-09', saturday))).toBe(false);
  });
});
