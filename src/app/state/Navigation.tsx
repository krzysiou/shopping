import type { ReactNode } from 'react';

import { createContext, useCallback, useContext, useMemo, useState } from 'react';

type ProductsTab = 'offers' | 'leaflets';

type Route =
  | { name: 'products'; tab?: ProductsTab }
  | { name: 'leaflet'; uuid: string; page: number }
  | { name: 'list'; id: number; naming?: boolean }
  | { name: 'settings' };

type NavigationValue = {
  route: Route;
  navigate: (route: Route) => void;
  /** To the screen before this one. */
  back: () => void;
};

const HISTORY_LIMIT = 30;

const NavigationContext = createContext<NavigationValue | null>(null);

/**
 * Minimal in-memory router with a history: the app has a handful of screens and
 * no URLs.
 */
const NavigationProvider = ({ children }: { children: ReactNode }) => {
  const [history, setHistory] = useState<Route[]>([{ name: 'products' }]);
  const route = history[history.length - 1] ?? { name: 'products' };

  const navigate = useCallback((next: Route) => {
    setHistory(current => [...current, next].slice(-HISTORY_LIMIT));
  }, []);
  const back = useCallback(() => {
    setHistory(current => (current.length > 1 ? current.slice(0, -1) : [{ name: 'products' }]));
  }, []);

  const value = useMemo(() => ({ route, navigate, back }), [route, navigate, back]);
  return <NavigationContext.Provider value={value}>{children}</NavigationContext.Provider>;
};

/**
 * Current route, `navigate()` and `back()`.
 */
const useNavigation = (): NavigationValue => {
  const value = useContext(NavigationContext);
  if (!value) {
    throw new Error('useNavigation must be used inside NavigationProvider');
  }
  return value;
};

export type { ProductsTab, Route };
export { NavigationProvider, useNavigation };
