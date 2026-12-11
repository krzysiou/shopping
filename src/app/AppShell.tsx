import { useEffect, useRef } from 'react';
import { PanelLeftOpen } from 'lucide-react';

import type { Route } from '@/app/state/Navigation';
import type { Settings } from '@/services/tauri-bridge/types';

import { DragStrip, Main, MainScroll, Shell, ShowSidebarButton, SidebarSlot } from '@/app/AppShell.styles';
import { useNavigation } from '@/app/state/Navigation';
import { BasketPanel } from '@/components/basket/BasketPanel';
import { Sidebar } from '@/components/sidebar/Sidebar';
import { useI18n } from '@/i18n/I18n';
import { ListScreen } from '@/screens/list/ListScreen';
import { LeafletViewer } from '@/screens/products/LeafletViewer';
import { ProductsScreen } from '@/screens/products/ProductsScreen';
import { SettingsScreen } from '@/screens/settings/SettingsScreen';

type Props = {
  settings: Settings;
  onSettings: (settings: Settings) => Promise<void>;
};

/** Which screen this is, for remembering how far it was scrolled. */
const screenKey = (route: Route): string => {
  switch (route.name) {
    case 'products':
      return `products:${route.tab ?? 'offers'}`;
    case 'leaflet':
      return `leaflet:${route.uuid}:${route.page}`;
    case 'list':
      return `list:${route.id}`;
    default:
      return route.name;
  }
};

/**
 * The screen matching the current route.
 */
const CurrentScreen = ({ settings, onSettings }: Props) => {
  const { route } = useNavigation();

  switch (route.name) {
    case 'products':
      return (
        <ProductsScreen
          tab={route.tab ?? 'offers'}
          basketHidden={settings.basketHidden}
          onShowBasket={() => onSettings({ ...settings, basketHidden: false })}
        />
      );
    case 'leaflet':
      return <LeafletViewer key={screenKey(route)} uuid={route.uuid} initialPage={route.page} />;
    case 'list':
      return <ListScreen key={route.id} id={route.id} naming={route.naming ?? false} />;
    case 'settings':
      return <SettingsScreen settings={settings} onSettings={onSettings} />;
  }
};

/**
 * Main window: sidebar, the current screen and, beside the products, the list
 * being filled.
 */
const AppShell = ({ settings, onSettings }: Props) => {
  const { t } = useI18n();
  const { route } = useNavigation();
  const scroller = useRef<HTMLDivElement>(null);
  const offsets = useRef(new Map<string, number>());
  const hidden = settings.sidebarHidden;
  const withBasket = route.name === 'products' && !settings.basketHidden;

  // Coming back to a screen returns to where it was left.
  const screen = screenKey(route);
  useEffect(() => {
    const element = scroller.current;
    element?.scrollTo({ top: offsets.current.get(screen) ?? 0 });
    const remember = () => element && offsets.current.set(screen, element.scrollTop);
    element?.addEventListener('scroll', remember, { passive: true });
    return () => element?.removeEventListener('scroll', remember);
  }, [screen]);

  const toggleSidebar = () => onSettings({ ...settings, sidebarHidden: !hidden });

  return (
    <Shell $sidebarHidden={hidden} $basket={withBasket}>
      <SidebarSlot aria-hidden={hidden} inert={hidden}>
        <Sidebar theme={settings.theme} onTheme={theme => onSettings({ ...settings, theme })} onHide={toggleSidebar} />
      </SidebarSlot>

      <Main>
        <DragStrip data-tauri-drag-region />
        <MainScroll ref={scroller}>
          <CurrentScreen settings={settings} onSettings={onSettings} />
        </MainScroll>
      </Main>

      {withBasket ? <BasketPanel onClose={() => onSettings({ ...settings, basketHidden: true })} /> : null}

      {hidden ? (
        <ShowSidebarButton onClick={toggleSidebar} title={t('nav.showSidebar')} aria-label={t('nav.showSidebar')}>
          <PanelLeftOpen size={17} />
        </ShowSidebarButton>
      ) : null}
    </Shell>
  );
};

export { AppShell };
