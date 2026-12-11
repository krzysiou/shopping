import { ArrowRight, PanelRightClose, ShoppingBasket } from 'lucide-react';

import { useBasket } from '@/app/state/Basket';
import { useNavigation } from '@/app/state/Navigation';
import { Empty, Foot, Head, Items, Panel, Row, RowText, Thumb, Title } from '@/components/basket/BasketPanel.styles';
import { ItemPriceLine } from '@/components/basket/ItemPriceLine';
import { ProductImage } from '@/components/product/ProductImage';
import { Button, IconButton } from '@/components/ui-kit/Button.styles';
import { Dropdown } from '@/components/ui-kit/Dropdown';
import { Stepper } from '@/components/ui-kit/Stepper';
import { Text } from '@/components/ui-kit/Text.styles';
import { useI18n } from '@/i18n/I18n';

/**
 * The list being filled, beside the products: what is on it, how many, and a
 * way to open it.
 */
const BasketPanel = ({ onClose }: { onClose: () => void }) => {
  const { t } = useI18n();
  const { navigate } = useNavigation();
  const { lists, target, setTarget, targetList, updateItem, removeItems } = useBasket();
  const items = targetList?.items.filter(item => !item.checked) ?? [];

  return (
    <Panel aria-label={t('basket.title')}>
      <Head>
        <Title>
          <h2>{t('basket.addTo')}</h2>
          <IconButton onClick={onClose} title={t('basket.hide')} aria-label={t('basket.hide')}>
            <PanelRightClose size={17} />
          </IconButton>
        </Title>
        {lists.length > 0 ? (
          <Dropdown
            ariaLabel={t('basket.addTo')}
            value={String(target)}
            onChange={value => setTarget(Number(value))}
            options={lists.map(list => ({ value: String(list.id), label: list.name }))}
          />
        ) : (
          <Text $tone="muted" $size="sm">
            {t('basket.newOnAdd')}
          </Text>
        )}
      </Head>

      <Items>
        {items.length === 0 ? (
          <Empty>
            <ShoppingBasket size={26} aria-hidden="true" />
            <p>{t('basket.empty')}</p>
          </Empty>
        ) : null}
        {items.map(item => (
          <Row key={item.id}>
            <Thumb>
              <ProductImage picture={item.picture} size={16} />
            </Thumb>
            <RowText>
              <span title={item.name}>{item.name}</span>
              {item.offer ? <ItemPriceLine offer={item.offer} short /> : null}
              {target !== null ? (
                <Stepper
                  name={item.name}
                  quantity={item.quantity}
                  onChange={quantity => updateItem(item, { quantity })}
                  onRemove={() => removeItems(target, [item])}
                />
              ) : null}
            </RowText>
          </Row>
        ))}
      </Items>

      {target !== null ? (
        <Foot>
          <Button $variant="primary" onClick={() => navigate({ name: 'list', id: target })}>
            {t('basket.open')} <ArrowRight size={15} />
          </Button>
        </Foot>
      ) : null}
    </Panel>
  );
};

export { BasketPanel };
