import { Plus } from 'lucide-react';

import type { Offer } from '@/services/tauri-bridge/types';

import { useBasket } from '@/app/state/Basket';
import { useDetails } from '@/app/state/Details';
import { OfferPrice } from '@/components/product/OfferPrice';
import {
  AddButton,
  Foot,
  Name,
  OpenDetails,
  Picture,
  Price,
  RowTile,
  Sticker,
  Tile,
  When,
} from '@/components/product/ProductCard.styles';
import { ProductImage } from '@/components/product/ProductImage';
import { Stepper } from '@/components/ui-kit/Stepper';
import { useValidityText } from '@/hooks/UseValidityText';
import { useI18n } from '@/i18n/I18n';
import { stickerText } from '@/utils/deals';
import { itemOfOffer } from '@/utils/shopping';
import { isOneDay, validityOf } from '@/utils/validity';

type Props = {
  offer: Offer;
  /** Marks the card, for example while its place on the page is pointed at. */
  highlighted?: boolean;
  /** Picture beside the text instead of above it. */
  row?: boolean;
  onHover?: (id: number | null) => void;
};

/**
 * One product on offer: its picture, the deal, the price, and how many of it
 * are on the chosen list. Clicking it opens everything known about it.
 */
const ProductCard = ({ offer, highlighted = false, row = false, onHover }: Props) => {
  const { t } = useI18n();
  const { target, targetList, addOffer, updateItem, removeItems } = useBasket();
  const showDetails = useDetails();
  const validityText = useValidityText();
  const validity = validityOf(offer.validFrom, offer.validTo);
  const item = itemOfOffer(targetList?.items ?? [], offer.title);
  const addLabel = t('products.add', { name: offer.title });
  const sticker = stickerText(offer.label);
  const Card = row ? RowTile : Tile;
  const badge = sticker ? (
    <Sticker $inline={row} title={offer.label}>
      {sticker}
    </Sticker>
  ) : null;

  return (
    <Card
      $highlighted={highlighted}
      $onList={item !== undefined}
      onMouseEnter={() => onHover?.(offer.id)}
      onMouseLeave={() => onHover?.(null)}
    >
      <Picture>
        <ProductImage picture={offer.picture} />
        {row ? null : badge}
      </Picture>
      {row ? badge : null}
      <Name title={offer.title}>{offer.title}</Name>
      <Price>
        <OfferPrice label={offer.label} priceCents={offer.priceCents} regularCents={offer.regularCents} />
        {offer.card ? <small>{t('promo.card')}</small> : null}
      </Price>
      <When $oneDay={isOneDay(validity)} $upcoming={offer.upcoming}>
        <span>{validityText(validity)}</span>
      </When>
      <OpenDetails onClick={() => showDetails(offer)} aria-label={t('details.open', { name: offer.title })} />
      <Foot>
        {item && target !== null ? (
          <Stepper
            wide
            name={offer.title}
            quantity={item.quantity}
            caption={t('basket.inList')}
            onChange={quantity => updateItem(item, { quantity })}
            onRemove={() => removeItems(target, [item])}
          />
        ) : (
          <AddButton onClick={() => addOffer(offer)} aria-label={addLabel}>
            <Plus size={16} /> {t('products.addShort')}
          </AddButton>
        )}
      </Foot>
    </Card>
  );
};

export { ProductCard };
