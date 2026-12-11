import { describe, expect, it } from 'vitest';

import { dealOf, isPerKilogram, stickerText } from '../../../src/utils/deals';

describe('dealOf', () => {
  it('reads free, fixed price and percentage deals', () => {
    expect(dealOf('1+1 gratis')).toEqual({ kind: 'free', buy: 1, free: 1 });
    expect(dealOf('Drugi za 5 zł')).toEqual({ kind: 'fixed', nth: 2, cents: 500 });
    expect(dealOf('Drugi 66% taniej, przy 2 szt.')).toEqual({ kind: 'percent', nth: 2, percent: 66 });
    expect(dealOf('55% taniej')).toBeNull();
  });
});

describe('stickerText', () => {
  it('leaves the number to buy for the price line', () => {
    expect(stickerText('Drugi 66% taniej, przy 2 szt.')).toBe('Drugi 66% taniej');
    expect(stickerText('przy 3 szt.')).toBe('');
  });

  it('knows a price that is for a kilogram', () => {
    expect(isPerKilogram('1+1 gratis, za 1 kg')).toBe(true);
    expect(isPerKilogram('1+1 gratis')).toBe(false);
    expect(stickerText('1+1 gratis, za 1 kg')).toBe('1+1 gratis');
  });
});
