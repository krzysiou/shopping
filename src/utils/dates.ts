import { getLocale } from '@/i18n/locale';

/**
 * `2026-12-07` as a local date, without time zone surprises.
 */
const parseDate = (date: string): Date => {
  const [year = 0, month = 1, day = 1] = date.split('-').map(Number);
  return new Date(year, month - 1, day);
};

/**
 * Day and short month, such as "7 Dec".
 */
const shortDate = (date: string, locale = getLocale()): string =>
  new Intl.DateTimeFormat(locale, { day: 'numeric', month: 'short' }).format(parseDate(date));

/**
 * A day with its weekday, such as "Sun 6 Dec".
 */
const weekDate = (date: string, locale = getLocale()): string =>
  new Intl.DateTimeFormat(locale, { weekday: 'short', day: 'numeric', month: 'short' })
    .format(parseDate(date))
    .replace(/^(\p{L}+),/u, '$1');

/**
 * "3 Dec – 9 Dec", or whichever end is known.
 */
const dateRange = (from: string | null, to: string | null, locale = getLocale()): string =>
  [from, to]
    .filter((date): date is string => date !== null)
    .map(date => shortDate(date, locale))
    .join(' – ');

/**
 * How long ago a timestamp was, such as "5 minutes ago".
 */
const relativeTime = (timestamp: string, now = Date.now(), locale = getLocale()): string => {
  const seconds = Math.round((new Date(timestamp).getTime() - now) / 1000);
  const format = new Intl.RelativeTimeFormat(locale, { numeric: 'auto' });
  if (Math.abs(seconds) < 60) {
    return format.format(0, 'second');
  }
  if (Math.abs(seconds) < 3600) {
    return format.format(Math.round(seconds / 60), 'minute');
  }
  if (Math.abs(seconds) < 86_400) {
    return format.format(Math.round(seconds / 3600), 'hour');
  }
  return format.format(Math.round(seconds / 86_400), 'day');
};

export { dateRange, parseDate, relativeTime, shortDate, weekDate };
