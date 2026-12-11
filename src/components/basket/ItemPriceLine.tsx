import type { ItemOffer } from '@/services/tauri-bridge/types';

import { OneDay, PriceLine } from '@/components/basket/ItemPriceLine.styles';
import { useDealText } from '@/hooks/UseDealText';
import { useValidityText } from '@/hooks/UseValidityText';
import { useI18n } from '@/i18n/I18n';
import { formatPrice } from '@/utils/money';
import { isOneDay, validityOf } from '@/utils/validity';

/**
 * The offer of a list item in one line: price, deal and when it holds. A single
 * day is always said, and stands out.
 */
const ItemPriceLine = ({ offer, short = false }: { offer: ItemOffer; short?: boolean }) => {
  const { t } = useI18n();
  const dealText = useDealText();
  const validityText = useValidityText();

  if (offer.expired) {
    return <PriceLine $ended>{t('promo.ended')}</PriceLine>;
  }
  const { basis, deal } = dealText(offer.label);
  const price =
    offer.priceCents !== null ? [formatPrice(offer.priceCents), basis].filter(Boolean).join(' ') : t('promo.noPrice');
  const validity = validityOf(offer.validFrom, offer.validTo);
  const oneDay = isOneDay(validity);
  const when = validityText(validity);
  const parts = short ? [price, offer.upcoming && !oneDay ? when : ''] : [price, deal || offer.label];
  if (!short && !oneDay) {
    parts.push(when);
  }

  return (
    <PriceLine>
      {parts.filter(Boolean).join(' · ')}
      {oneDay ? <OneDay>{when}</OneDay> : null}
    </PriceLine>
  );
};

export { ItemPriceLine };
