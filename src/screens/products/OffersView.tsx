import { useRef, useState } from 'react';
import { PackageSearch, Search as SearchIcon, X } from 'lucide-react';

import { useRefresh } from '@/app/state/Refresh';
import { ProductCard } from '@/components/product/ProductCard';
import { CardGrid } from '@/components/product/ProductCard.styles';
import { Button, IconButton } from '@/components/ui-kit/Button.styles';
import { Dropdown } from '@/components/ui-kit/Dropdown';
import { EmptyState, ErrorBanner, Spinner } from '@/components/ui-kit/Feedback';
import { Input } from '@/components/ui-kit/Form.styles';
import { useDebouncedValue } from '@/hooks/UseDebouncedValue';
import { useResource } from '@/hooks/UseResource';
import { useShortcut } from '@/hooks/UseShortcut';
import { useI18n } from '@/i18n/I18n';
import { Chips, Count, FilterBar, FilterRow, More, Search } from '@/screens/products/ProductsScreen.styles';
import { api } from '@/services/tauri-bridge/commands';
import { categoryLabel } from '@/utils/categories';

const PAGE_SIZE = 60;
const MAX_LIMIT = 600;

type Filters = { search: string; category: string; leafletUuid: string; limit: number };

const NONE: Filters = { search: '', category: '', leafletUuid: '', limit: PAGE_SIZE };

/** Kept while the app runs, so coming back shows what was being looked at. */
let remembered: Filters = NONE;

/**
 * Every product on offer, with search, categories and a choice of leaflet.
 */
const OffersView = () => {
  const { t, tn } = useI18n();
  const { progress, refresh } = useRefresh();
  const [filters, setFilters] = useState(remembered);
  const input = useRef<HTMLInputElement>(null);
  useShortcut('f', () => input.current?.select());

  const change = (patch: Partial<Filters>) => {
    remembered = { ...filters, limit: PAGE_SIZE, ...patch };
    setFilters(remembered);
  };

  const query = useDebouncedValue(filters.search.trim(), 200);
  const filter = { ...filters, search: query };
  const offers = useResource(`offers:${progress.revision}:${JSON.stringify(filter)}`, () => api.listOffers(filter));
  const leaflets = useResource(`leaflets:${progress.revision}`, api.listLeaflets);

  const items = offers.data?.items ?? [];
  const total = offers.data?.total ?? 0;
  const categories = offers.data?.categories ?? [];
  const everything = categories.reduce((sum, entry) => sum + entry.count, 0);
  const filtered = query !== '' || filters.category !== '' || filters.leafletUuid !== '';
  const percent = progress.total > 0 ? Math.round((progress.done / progress.total) * 100) : 0;

  const empty = filtered ? (
    <EmptyState
      icon={<PackageSearch size={28} />}
      title={t('products.noMatch')}
      action={<Button onClick={() => change(NONE)}>{t('products.clearFilters')}</Button>}
    />
  ) : (
    <EmptyState
      icon={progress.running ? <Spinner size={26} /> : <PackageSearch size={28} />}
      title={progress.running ? `${t('products.reading')} ${percent}%` : t('products.noneYet')}
      action={
        progress.running ? undefined : (
          <Button $variant="primary" onClick={refresh}>
            {t('sync.now')}
          </Button>
        )
      }
    >
      {progress.running ? t('products.downloading') : t('products.noneYetHint')}
    </EmptyState>
  );

  return (
    <>
      <FilterBar>
        <FilterRow>
          <Search>
            <SearchIcon size={15} aria-hidden="true" />
            <Input
              ref={input}
              value={filters.search}
              placeholder={t('products.search')}
              aria-label={t('products.search')}
              onChange={event => change({ search: event.target.value })}
              onKeyDown={event => event.key === 'Escape' && change({ search: '' })}
            />
            {filters.search !== '' ? (
              <IconButton onClick={() => change({ search: '' })} aria-label={t('products.clearSearch')}>
                <X size={14} />
              </IconButton>
            ) : null}
          </Search>
          <Dropdown
            ariaLabel={t('details.leaflet')}
            value={filters.leafletUuid}
            onChange={leafletUuid => change({ leafletUuid, category: '' })}
            options={[
              { value: '', label: t('products.allLeaflets') },
              ...(leaflets.data ?? [])
                .filter(entry => !entry.expired)
                .map(entry => ({ value: entry.uuid, label: entry.title })),
            ]}
          />
        </FilterRow>
      </FilterBar>

      {categories.length > 0 ? (
        <Chips role="group" aria-label={t('details.category')}>
          <button type="button" aria-pressed={filters.category === ''} onClick={() => change({ category: '' })}>
            {t('products.allCategories')} <small>{everything}</small>
          </button>
          {categories.map(entry => (
            <button
              key={entry.key}
              type="button"
              aria-pressed={filters.category === entry.key}
              onClick={() => change({ category: filters.category === entry.key ? '' : entry.key })}
            >
              {t(categoryLabel(entry.key))} <small>{entry.count}</small>
            </button>
          ))}
        </Chips>
      ) : null}

      {offers.error ? <ErrorBanner>{offers.error}</ErrorBanner> : null}
      {!offers.data && !offers.error ? <Spinner size={22} /> : null}
      {offers.data && items.length === 0 ? empty : null}

      {items.length > 0 ? (
        <>
          <Count>
            <span aria-live="polite">{tn('products.count', total)}</span>
            <span>{t('products.notice')}</span>
          </Count>
          <CardGrid>
            {items.map(offer => (
              <ProductCard key={offer.id} offer={offer} />
            ))}
          </CardGrid>
        </>
      ) : null}

      {items.length < total && filters.limit < MAX_LIMIT ? (
        <More>
          <Button onClick={() => change({ limit: filters.limit + PAGE_SIZE })} disabled={offers.loading}>
            {t('products.more')}
          </Button>
        </More>
      ) : null}
    </>
  );
};

export { OffersView };
