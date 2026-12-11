import type { ReactNode } from 'react';

import { createContext, useCallback, useContext, useEffect, useMemo, useState } from 'react';
import { listen } from '@tauri-apps/api/event';

import type { RefreshProgress } from '@/services/tauri-bridge/types';

import { api, errorMessage } from '@/services/tauri-bridge/commands';
import { REFRESH_PROGRESS } from '@/services/tauri-bridge/events';

type RefreshValue = {
  progress: RefreshProgress;
  /** Download the current leaflets now. */
  refresh: () => void;
};

const IDLE: RefreshProgress = { running: false, stage: '', done: 0, total: 0, error: null, revision: 0 };

const RefreshContext = createContext<RefreshValue | null>(null);

/**
 * Follows the background reading of the leaflets, and starts one
 * when the app opens with old data.
 */
const RefreshProvider = ({ children }: { children: ReactNode }) => {
  const [progress, setProgress] = useState<RefreshProgress>(IDLE);
  const fail = useCallback((caught: unknown) => {
    setProgress(current => ({ ...current, error: errorMessage(caught) }));
  }, []);

  useEffect(() => {
    const unlisten = listen<RefreshProgress>(REFRESH_PROGRESS, event => setProgress(event.payload));
    unlisten
      .then(() => api.refreshStatus())
      .then(setProgress)
      .then(() => api.startRefresh(false))
      .catch(fail);
    return () => {
      unlisten.then(stop => stop()).catch(fail);
    };
  }, [fail]);

  const refresh = useCallback(() => {
    api.startRefresh(true).catch(fail);
  }, [fail]);

  const value = useMemo(() => ({ progress, refresh }), [progress, refresh]);
  return <RefreshContext.Provider value={value}>{children}</RefreshContext.Provider>;
};

/**
 * Refresh progress and `refresh()`. `progress.revision` changes whenever new
 * data was saved, so put it in resource keys.
 */
const useRefresh = (): RefreshValue => {
  const value = useContext(RefreshContext);
  if (!value) {
    throw new Error('useRefresh must be used inside RefreshProvider');
  }
  return value;
};

export { RefreshProvider, useRefresh };
