import { useEffect, useState } from 'react';
import { ArrowLeft, ChevronLeft, ChevronRight, ExternalLink } from 'lucide-react';

import { useDetails } from '@/app/state/Details';
import { useNavigation } from '@/app/state/Navigation';
import { useRefresh } from '@/app/state/Refresh';
import { ProductCard } from '@/components/product/ProductCard';
import { RowList } from '@/components/product/ProductCard.styles';
import { Button, IconButton } from '@/components/ui-kit/Button.styles';
import { ErrorBanner, Spinner } from '@/components/ui-kit/Feedback';
import { Page } from '@/components/ui-kit/Layout.styles';
import { Text } from '@/components/ui-kit/Text.styles';
import { useResource } from '@/hooks/UseResource';
import { useValidityText } from '@/hooks/UseValidityText';
import { useI18n } from '@/i18n/I18n';
import { Hotspot, PageFrame, Pager, Viewer, ViewerHeader } from '@/screens/products/LeafletViewer.styles';
import { api } from '@/services/tauri-bridge/commands';
import { dateRange } from '@/utils/dates';
import { isOneDay, validityOf } from '@/utils/validity';

type Props = {
  uuid: string;
  initialPage: number;
};

/**
 * A leaflet page by page. Offers can be picked on the page itself or from the
 * cards beside it.
 */
const LeafletViewer = ({ uuid, initialPage }: Props) => {
  const { t } = useI18n();
  const { back } = useNavigation();
  const { progress } = useRefresh();
  const showDetails = useDetails();
  const validityText = useValidityText();
  const pages = useResource(`leaflet:${uuid}:${progress.revision}`, () => api.leafletPages(uuid));
  const leaflets = useResource(`leaflets:${progress.revision}`, api.listLeaflets);
  const [number, setNumber] = useState(initialPage);
  const [pointed, setPointed] = useState<number | null>(null);

  const all = pages.data ?? [];
  const found = all.findIndex(page => page.page === number);
  const index = found < 0 ? 0 : found;
  const current = all[index];
  const previous = all[index - 1]?.page;
  const next = all[index + 1]?.page;
  const title = leaflets.data?.find(entry => entry.uuid === uuid)?.title ?? '';

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      const target = event.key === 'ArrowLeft' ? previous : event.key === 'ArrowRight' ? next : undefined;
      if (target !== undefined && !(event.target instanceof HTMLInputElement)) {
        setNumber(target);
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [previous, next]);

  return (
    <Page>
      <ViewerHeader>
        <IconButton onClick={back} title={t('common.back')} aria-label={t('common.back')}>
          <ArrowLeft size={18} />
        </IconButton>
        <div>
          <h1>{title}</h1>
          <p>{dateRange(current?.validFrom ?? null, current?.validTo ?? null)}</p>
        </div>
        <Pager>
          <IconButton
            disabled={previous === undefined}
            onClick={() => previous !== undefined && setNumber(previous)}
            aria-label={t('leaflets.previous')}
          >
            <ChevronLeft size={18} />
          </IconButton>
          <span aria-live="polite">{t('leaflets.page', { page: index + 1, total: all.length })}</span>
          <IconButton
            disabled={next === undefined}
            onClick={() => next !== undefined && setNumber(next)}
            aria-label={t('leaflets.next')}
          >
            <ChevronRight size={18} />
          </IconButton>
        </Pager>
        <Button onClick={() => api.openLeaflet(uuid)} title={t('leaflets.open')}>
          <ExternalLink size={15} /> {t('leaflets.openShort')}
        </Button>
      </ViewerHeader>

      {pages.error ? <ErrorBanner>{pages.error}</ErrorBanner> : null}
      {!current && !pages.error ? <Spinner size={22} /> : null}

      {current ? (
        <Viewer>
          <PageFrame>
            <img src={current.imageUrl} alt={t('leaflets.page', { page: index + 1, total: all.length })} />
            {current.offers.map(offer => {
              const [left, top, width, height] = offer.area;
              const validity = validityOf(offer.validFrom, offer.validTo);
              const oneDay = isOneDay(validity) ? validityText(validity) : '';
              return (
                <Hotspot
                  key={offer.id}
                  $active={pointed === offer.id}
                  aria-label={[t('details.open', { name: offer.title }), oneDay].filter(Boolean).join(', ')}
                  title={[offer.title, oneDay].filter(Boolean).join(' — ')}
                  style={{
                    left: `${left * 100}%`,
                    top: `${top * 100}%`,
                    width: `${width * 100}%`,
                    height: `${height * 100}%`,
                  }}
                  onMouseEnter={() => setPointed(offer.id)}
                  onMouseLeave={() => setPointed(null)}
                  onClick={() => showDetails(offer)}
                />
              );
            })}
          </PageFrame>
          <div>
            {current.offers.length === 0 ? <Text $tone="muted">{t('leaflets.noOffers')}</Text> : null}
            <RowList>
              {current.offers.map(offer => (
                <ProductCard key={offer.id} row offer={offer} highlighted={pointed === offer.id} onHover={setPointed} />
              ))}
            </RowList>
          </div>
        </Viewer>
      ) : null}
    </Page>
  );
};

export { LeafletViewer };
