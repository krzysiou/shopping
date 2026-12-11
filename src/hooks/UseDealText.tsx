import { useCallback } from 'react';

import { useI18n } from '@/i18n/I18n';
import { dealOf, isPerKilogram, requiredCount } from '@/utils/deals';
import { formatPrice } from '@/utils/money';

type DealText = {
  /** What the shown price is for, such as "per item". */
  basis: string;
  /** The deal in words, such as "The 2nd one is free". */
  deal: string;
};

/**
 * Plain words for an offer label.
 */
const useDealText = () => {
  const { t } = useI18n();

  return useCallback(
    (label: string): DealText => {
      const deal = dealOf(label);
      const count = requiredCount(label);
      const single = isPerKilogram(label) ? t('deal.perKilogram') : deal ? t('deal.single') : '';
      const basis = count !== null ? t('deal.each', { count }) : single;
      if (!deal) {
        return { basis, deal: '' };
      }
      if (deal.kind === 'free') {
        const text =
          deal.buy === 1 && deal.free === 1 ? t('deal.secondFree') : t('deal.free', { buy: deal.buy, free: deal.free });
        return { basis, deal: text };
      }
      const key = deal.nth === 2 ? 'second' : 'third';
      return {
        basis,
        deal:
          deal.kind === 'fixed'
            ? t(`deal.${key}For`, { price: formatPrice(deal.cents) })
            : t(`deal.${key}Off`, { percent: deal.percent }),
      };
    },
    [t],
  );
};

export { useDealText };
