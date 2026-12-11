import { PanelRightOpen } from 'lucide-react';

import type { ProductsTab } from '@/app/state/Navigation';

import { useBasket } from '@/app/state/Basket';
import { useNavigation } from '@/app/state/Navigation';
import { useRefresh } from '@/app/state/Refresh';
import { Button } from '@/components/ui-kit/Button.styles';
import { ErrorBanner } from '@/components/ui-kit/Feedback';
import { Segmented } from '@/components/ui-kit/Form.styles';
import { Page, PageHeader, Row } from '@/components/ui-kit/Layout.styles';
import { useI18n } from '@/i18n/I18n';
import { LeafletsView } from '@/screens/products/LeafletsView';
import { OffersView } from '@/screens/products/OffersView';

type Props = {
  tab: ProductsTab;
  basketHidden: boolean;
  onShowBasket: () => void;
};

/**
 * Everything on offer in the current leaflets, as products or page by page.
 */
const ProductsScreen = ({ tab, basketHidden, onShowBasket }: Props) => {
  const { t } = useI18n();
  const { navigate } = useNavigation();
  const { progress } = useRefresh();
  const { targetList } = useBasket();
  const inList = targetList?.items.filter(item => !item.checked).length ?? 0;

  return (
    <Page>
      <PageHeader>
        <div>
          <h1>{t('products.title')}</h1>
          <p>{t('products.subtitle')}</p>
        </div>
        <Row $wrap={false}>
          <Segmented>
            {(['offers', 'leaflets'] as const).map(value => (
              <button
                key={value}
                type="button"
                aria-pressed={tab === value}
                onClick={() => tab !== value && navigate({ name: 'products', tab: value })}
              >
                {t(`products.tab.${value}`)}
              </button>
            ))}
          </Segmented>
          {basketHidden ? (
            <Button onClick={onShowBasket}>
              <PanelRightOpen size={16} /> {t('basket.show', { count: inList })}
            </Button>
          ) : null}
        </Row>
      </PageHeader>

      {progress.error ? <ErrorBanner>{progress.error}</ErrorBanner> : null}
      {tab === 'offers' ? <OffersView /> : <LeafletsView />}
    </Page>
  );
};

export { ProductsScreen };
