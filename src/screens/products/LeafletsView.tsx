import { BookOpen } from 'lucide-react';

import { useNavigation } from '@/app/state/Navigation';
import { useRefresh } from '@/app/state/Refresh';
import { EmptyState, ErrorBanner } from '@/components/ui-kit/Feedback';
import { Chip } from '@/components/ui-kit/Form.styles';
import { Row } from '@/components/ui-kit/Layout.styles';
import { Text } from '@/components/ui-kit/Text.styles';
import { useResource } from '@/hooks/UseResource';
import { useI18n } from '@/i18n/I18n';
import { LeafletCard, Leaflets } from '@/screens/products/ProductsScreen.styles';
import { api } from '@/services/tauri-bridge/commands';
import { dateRange } from '@/utils/dates';

/**
 * The current leaflets, to read page by page.
 */
const LeafletsView = () => {
  const { t, tn } = useI18n();
  const { navigate } = useNavigation();
  const { progress } = useRefresh();
  const leaflets = useResource(`leaflets:${progress.revision}`, api.listLeaflets);

  if (leaflets.error) {
    return <ErrorBanner>{leaflets.error}</ErrorBanner>;
  }
  if (leaflets.data?.length === 0) {
    return (
      <EmptyState icon={<BookOpen size={28} />} title={t('leaflets.none')}>
        {progress.running ? t('products.downloading') : t('products.noneYetHint')}
      </EmptyState>
    );
  }

  return (
    <Leaflets>
      {leaflets.data?.map(entry => (
        <LeafletCard
          key={entry.uuid}
          $dimmed={entry.expired}
          onClick={() => navigate({ name: 'leaflet', uuid: entry.uuid, page: 1 })}
        >
          <img src={entry.coverUrl} alt="" loading="lazy" />
          <h3>{entry.title}</h3>
          <Text $tone="muted" $size="sm">
            {dateRange(entry.validFrom, entry.validTo)}
          </Text>
          <Row>
            <Chip>{tn('leaflets.pages', entry.pageCount)}</Chip>
            {entry.offerCount > 0 ? <Chip $tone="accent">{tn('leaflets.offers', entry.offerCount)}</Chip> : null}
            {entry.upcoming ? <Chip $tone="warning">{t('leaflets.upcoming')}</Chip> : null}
            {entry.expired ? <Chip>{t('leaflets.expired')}</Chip> : null}
          </Row>
        </LeafletCard>
      ))}
    </Leaflets>
  );
};

export { LeafletsView };
