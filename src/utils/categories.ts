import type { MessageKey } from '@/i18n/translate';

/** Matches `src-tauri/src/promo/category.rs`: the order a shop is walked. */
const CATEGORIES = [
  'produce',
  'bakery',
  'dairy',
  'meat',
  'frozen',
  'pantry',
  'sweets',
  'drinks',
  'care',
  'household',
  'baby',
  'pets',
  'clothing',
  'leisure',
  'other',
] as const;

type Category = (typeof CATEGORIES)[number];

/**
 * Where a category sorts. Unknown ones, such as those stored by an earlier
 * version, count as "other".
 */
const categoryPosition = (category: string): number => {
  const found = (CATEGORIES as readonly string[]).indexOf(category);
  return found < 0 ? CATEGORIES.length - 1 : found;
};

const categoryLabel = (category: string): MessageKey =>
  `category.${CATEGORIES[categoryPosition(category)] ?? 'other'}` as MessageKey;

export type { Category };
export { CATEGORIES, categoryLabel, categoryPosition };
