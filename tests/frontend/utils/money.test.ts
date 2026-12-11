import { describe, expect, it } from 'vitest';

import { formatPrice } from '../../../src/utils/money';

describe('formatPrice', () => {
  it('writes grosze the Polish way', () => {
    expect(formatPrice(849)).toBe('8,49 zł');
    expect(formatPrice(5)).toBe('0,05 zł');
    expect(formatPrice(12000)).toBe('120,00 zł');
  });
});
