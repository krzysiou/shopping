/**
 * What an offer label such as "1+1 gratis" or "Drugi za 5 zł" means.
 */
type Deal =
  | { kind: 'free'; buy: number; free: number }
  | { kind: 'fixed'; nth: 2 | 3; cents: number }
  | { kind: 'percent'; nth: 2 | 3; percent: number };

const dealOf = (label: string): Deal | null => {
  const free = /^(\d)\+(\d) gratis/.exec(label);
  if (free) {
    return { kind: 'free', buy: Number(free[1]), free: Number(free[2]) };
  }
  const further = /^(Drugi|Trzeci) (?:za (\d+) zł|(\d+)% taniej)/.exec(label);
  if (!further) {
    return null;
  }
  const nth = further[1] === 'Trzeci' ? 3 : 2;
  return further[2]
    ? { kind: 'fixed', nth, cents: Number(further[2]) * 100 }
    : { kind: 'percent', nth, percent: Number(further[3]) };
};

/**
 * How many items must be bought for the shown price to hold, when it is not
 * simply the price of one item.
 */
const requiredCount = (label: string): number | null => {
  const found = /przy (\d+) szt/.exec(label);
  return found ? Number(found[1]) : null;
};

/**
 * The short form of a label for a card's sticker. How many must be bought is
 * written beside the price instead.
 */
const stickerText = (label: string): string => label.replace(/(, )?(przy \d+ szt\.|za 1 kg)/g, '');

/**
 * Whether the shown price is what a kilogram costs.
 */
const isPerKilogram = (label: string): boolean => label.endsWith('za 1 kg');

export type { Deal };
export { dealOf, isPerKilogram, requiredCount, stickerText };
