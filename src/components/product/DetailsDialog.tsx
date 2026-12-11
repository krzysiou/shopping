import { useState } from 'react';
import { createPortal } from 'react-dom';
import { BookOpen, Plus, X } from 'lucide-react';

import type { Offer } from '@/services/tauri-bridge/types';

import { useBasket } from '@/app/state/Basket';
import { useNavigation } from '@/app/state/Navigation';
import { Body, Deal, Foot, FootEnd, Head, Info, Photo, Sheet } from '@/components/product/DetailsDialog.styles';
import { OfferPrice } from '@/components/product/OfferPrice';
import { ProductImage } from '@/components/product/ProductImage';
import { Button, IconButton } from '@/components/ui-kit/Button.styles';
import { Backdrop } from '@/components/ui-kit/Dialog.styles';
import { Dropdown } from '@/components/ui-kit/Dropdown';
import { Stepper } from '@/components/ui-kit/Stepper';
import { Text } from '@/components/ui-kit/Text.styles';
import { useModal } from '@/hooks/UseModal';
import { useResource } from '@/hooks/UseResource';
import { useValidityText } from '@/hooks/UseValidityText';
import { useI18n } from '@/i18n/I18n';
import { api } from '@/services/tauri-bridge/commands';
import { categoryLabel } from '@/utils/categories';
import { dateRange } from '@/utils/dates';
import { dealOf } from '@/utils/deals';
import { itemOfOffer } from '@/utils/shopping';
import { isOneDay, validityOf } from '@/utils/validity';

type Props = {
  offer: Offer;
  onClose: () => void;
};

/**
 * Everything known about a product on offer, and a way to put it on any list.
 */
const DetailsDialog = ({ offer, onClose }: Props) => {
  const { t } = useI18n();
  const { navigate } = useNavigation();
  const { lists, target, addOffer, changes } = useBasket();
  const [listId, setListId] = useState(target);
  const [quantity, setQuantity] = useState(1);
  const panel = useModal<HTMLDivElement>(onClose);
  const validityText = useValidityText();
  const validity = validityOf(offer.validFrom, offer.validTo);

  const chosen = lists.some(list => list.id === listId) ? listId : target;
  const list = useResource(`details:${chosen}:${changes}`, async () => (chosen === null ? null : api.getList(chosen)));
  const onList = list.data && list.data.id === chosen ? (itemOfOffer(list.data.items, offer.title)?.quantity ?? 0) : 0;

  const add = async () => {
    await addOffer(offer, chosen ?? undefined, quantity);
    setQuantity(1);
  };

  const seePage = () => {
    onClose();
    navigate({ name: 'leaflet', uuid: offer.leafletUuid, page: offer.page });
  };

  return createPortal(
    <Backdrop onMouseDown={event => event.target === event.currentTarget && onClose()}>
      <Sheet ref={panel} role="dialog" aria-modal="true" aria-label={offer.title}>
        <Head>
          <h2 title={offer.title}>{offer.title}</h2>
          <IconButton onClick={onClose} title={t('details.close')} aria-label={t('details.close')}>
            <X size={18} />
          </IconButton>
        </Head>
        <Body>
          <Photo>
            <ProductImage picture={offer.picture} size={56} />
          </Photo>
          <Info>
            <Deal>
              {dealOf(offer.label) ? null : <Text>{offer.label || t('promo.sale')}</Text>}
              <OfferPrice label={offer.label} priceCents={offer.priceCents} regularCents={offer.regularCents} />
              {offer.unitPrice ? <small>{offer.unitPrice}</small> : null}
            </Deal>
            <dl>
              <dt>{t(offer.upcoming && !isOneDay(validity) ? 'details.starts' : 'details.valid')}</dt>
              <dd>
                {isOneDay(validity) || validity?.kind === 'ended' ? (
                  <Text $tone="warning">{validityText(validity)}</Text>
                ) : (
                  dateRange(offer.validFrom, offer.validTo)
                )}
              </dd>
              {offer.card ? (
                <>
                  <dt>{t('details.requires')}</dt>
                  <dd>{t('promo.card')}</dd>
                </>
              ) : null}
              <dt>{t('details.category')}</dt>
              <dd>{t(categoryLabel(offer.category))}</dd>
              <dt>{t('details.leaflet')}</dt>
              <dd>{offer.leafletTitle}</dd>
            </dl>
            <Button $size="sm" onClick={seePage}>
              <BookOpen size={14} /> {t('promo.seePage', { page: offer.page })}
            </Button>
            <Text $tone="faint" $size="sm">
              {t('details.readNotice')}
            </Text>
          </Info>
        </Body>
        <Foot>
          {lists.length > 0 ? (
            <Dropdown
              ariaLabel={t('basket.addTo')}
              value={String(chosen)}
              onChange={value => setListId(Number(value))}
              options={lists.map(entry => ({ value: String(entry.id), label: entry.name }))}
            />
          ) : (
            <Text $tone="muted">{t('basket.newOnAdd')}</Text>
          )}
          {onList > 0 ? <Text $tone="muted">{t('basket.onList', { count: onList })}</Text> : null}
          <FootEnd>
            <Stepper name={offer.title} quantity={quantity} onChange={setQuantity} />
            <Button $variant="primary" onClick={add}>
              <Plus size={15} /> {t('details.add')}
            </Button>
          </FootEnd>
        </Foot>
      </Sheet>
    </Backdrop>,
    document.body,
  );
};

export { DetailsDialog };
