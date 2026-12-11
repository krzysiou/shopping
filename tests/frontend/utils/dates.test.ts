import { describe, expect, it } from 'vitest';

import { dateRange, relativeTime, shortDate } from '../../../src/utils/dates';

describe('dates', () => {
  it('formats days without time zone shifts', () => {
    expect(shortDate('2026-12-07', 'en-GB')).toBe('7 Dec');
    expect(dateRange('2026-12-03', '2026-12-09', 'en-GB')).toBe('3 Dec – 9 Dec');
    expect(dateRange(null, '2026-12-09', 'en-GB')).toBe('9 Dec');
  });

  it('says how long ago something happened', () => {
    const now = Date.parse('2026-12-05T12:00:00Z');
    expect(relativeTime('2026-12-05T11:00:00Z', now, 'en-GB')).toBe('1 hour ago');
    expect(relativeTime('2026-12-05T11:59:50Z', now, 'en-GB')).toBe('now');
  });
});
