import { Amounts } from '@/components/product/ProductCard.styles';
import { useDealText } from '@/hooks/UseDealText';
import { useI18n } from '@/i18n/I18n';
import { formatPrice } from '@/utils/money';

type Props = {
  label: string;
  priceCents: number | null;
  regularCents: number | null;
};

/**
 * The price of an offer and what the deal means. Says so when the leaflet gave
 * no price, rather than leaving a gap.
 */
const OfferPrice = ({ label, priceCents, regularCents }: Props) => {
  const { t } = useI18n();
  const { basis, deal } = useDealText()(label);

  return (
    <>
      <Amounts>
        {priceCents === null ? <em>{t('promo.noPrice')}</em> : <strong>{formatPrice(priceCents)}</strong>}
        {regularCents === null ? null : <s>{formatPrice(regularCents)}</s>}
      </Amounts>
      {priceCents !== null && basis ? <small>{basis}</small> : null}
      {deal ? <b>{deal}</b> : null}
    </>
  );
};

export { OfferPrice };
