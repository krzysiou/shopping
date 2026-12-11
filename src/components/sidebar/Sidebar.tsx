import {
  ListChecks,
  Monitor,
  Moon,
  PanelLeftClose,
  Plus,
  RefreshCw,
  Settings as SettingsIcon,
  Sun,
  Tag,
} from 'lucide-react';

import type { ThemePreference } from '@/services/tauri-bridge/types';

import { useBasket } from '@/app/state/Basket';
import { useNavigation } from '@/app/state/Navigation';
import { useRefresh } from '@/app/state/Refresh';
import {
  Aside,
  Brand,
  BrandName,
  Count,
  Footer,
  FooterRow,
  ListName,
  NavItem,
  NavList,
  Section,
  SyncBar,
  SyncPill,
} from '@/components/sidebar/Sidebar.styles';
import { IconButton } from '@/components/ui-kit/Button.styles';
import { Spinner } from '@/components/ui-kit/Feedback';
import { useResource } from '@/hooks/UseResource';
import { useShortcut } from '@/hooks/UseShortcut';
import { useI18n } from '@/i18n/I18n';
import logo from '@/resources/icon.svg';
import { api } from '@/services/tauri-bridge/commands';
import { relativeTime } from '@/utils/dates';

const NEXT_THEME: Record<ThemePreference, ThemePreference> = {
  system: 'light',
  light: 'dark',
  dark: 'system',
};

const THEME_ICON = {
  system: <Monitor size={16} />,
  light: <Sun size={16} />,
  dark: <Moon size={16} />,
};

type Props = {
  theme: ThemePreference;
  onTheme: (theme: ThemePreference) => void;
  onHide: () => void;
};

/**
 * Left navigation with the data status, the theme switch and the hide button.
 * The brand strip doubles as the window drag area.
 */
const Sidebar = ({ theme, onTheme, onHide }: Props) => {
  const { route, navigate } = useNavigation();
  const { progress, refresh } = useRefresh();
  const { lists, change } = useBasket();
  const { t } = useI18n();
  const info = useResource(`app-info:${progress.revision}`, api.appInfo);

  // A new list opens straight away with its name ready to be typed over.
  const create = () =>
    change(async () => {
      const id = await api.createList(t('lists.defaultName'));
      navigate({ name: 'list', id, naming: true });
    });
  useShortcut('n', create);

  const lastRefreshed = info.data?.lastRefreshed;
  const percent = progress.total > 0 ? Math.round((progress.done / progress.total) * 100) : 0;
  const stage = progress.stage
    ? `${t(`sync.${progress.stage}`)}${progress.total > 0 ? ` ${progress.done}/${progress.total}` : ''}`
    : t('sync.working');
  const status = progress.running
    ? stage
    : progress.error
      ? t('sync.failed')
      : lastRefreshed
        ? t('sync.updatedAgo', { time: relativeTime(lastRefreshed) })
        : t('sync.never');
  const tone = progress.running ? 'busy' : progress.error ? 'error' : lastRefreshed ? 'ok' : 'idle';
  const themeLabel = t('nav.theme', { theme: t(`theme.${theme}`) });
  const productsActive = route.name === 'products' || route.name === 'leaflet';

  return (
    <Aside>
      <Brand data-tauri-drag-region>
        <img src={logo} alt="" data-tauri-drag-region />
        <BrandName data-tauri-drag-region>Shopping</BrandName>
      </Brand>

      <NavList aria-label={t('nav.main')}>
        <NavItem $active={productsActive} onClick={() => navigate({ name: 'products' })}>
          <Tag size={17} /> {t('nav.products')}
        </NavItem>

        <Section>
          <h2>{t('nav.lists')}</h2>
          <IconButton onClick={create} title={`${t('lists.new')} (⌘N)`} aria-label={t('lists.new')}>
            <Plus size={16} />
          </IconButton>
        </Section>
        {lists.map(list => {
          const open = list.itemCount - list.checkedCount;
          const active = route.name === 'list' && route.id === list.id;
          return (
            <NavItem
              key={list.id}
              $active={active}
              aria-current={active ? 'page' : undefined}
              onClick={() => navigate({ name: 'list', id: list.id })}
            >
              <ListChecks size={17} />
              <ListName title={list.name}>{list.name}</ListName>
              {open > 0 ? <Count>{open}</Count> : null}
            </NavItem>
          );
        })}
        {lists.length === 0 ? (
          <NavItem $active={false} onClick={create}>
            <Plus size={17} /> {t('lists.new')}
          </NavItem>
        ) : null}
      </NavList>

      <Footer>
        <SyncPill
          $tone={tone}
          disabled={progress.running}
          onClick={refresh}
          title={progress.error ?? t('sync.now')}
          aria-label={`${status}. ${t('sync.now')}`}
        >
          {progress.running ? <Spinner size={14} /> : <RefreshCw className="icon" size={14} aria-hidden="true" />}
          <span className="label">
            <span className="status">{status}</span>
            <span className="action">{t('sync.now')}</span>
          </span>
        </SyncPill>
        {progress.running && progress.total > 0 ? <SyncBar $percent={percent} /> : null}
        <FooterRow>
          <NavItem $active={route.name === 'settings'} onClick={() => navigate({ name: 'settings' })}>
            <SettingsIcon size={17} /> {t('nav.settings')}
          </NavItem>
          <IconButton onClick={() => onTheme(NEXT_THEME[theme])} title={themeLabel} aria-label={themeLabel}>
            {THEME_ICON[theme]}
          </IconButton>
          <IconButton onClick={onHide} title={t('nav.hideSidebar')} aria-label={t('nav.hideSidebar')}>
            <PanelLeftClose size={17} />
          </IconButton>
        </FooterRow>
      </Footer>
    </Aside>
  );
};

export { Sidebar };
