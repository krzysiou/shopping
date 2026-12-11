import { useCallback, useEffect, useRef, useState } from 'react';

import { errorMessage } from '@/services/tauri-bridge/commands';
import { createResultCache } from '@/utils/result-cache';

type Resource<T> = {
  data: T | undefined;
  error: string | null;
  loading: boolean;
  reload: () => Promise<void>;
};

const CACHE_LIMIT = 60;

/**
 * Last result per key. A screen that mounts again starts from it, so
 * switching between screens shows content straight away instead of an empty
 * layout that fills in a moment later. The fresh data replaces it silently.
 */
const cache = createResultCache(CACHE_LIMIT);

/**
 * Loads data with `load` and reloads it whenever `key` changes or `reload()`
 * is called. The previous data stays visible while the new data loads, so
 * layouts do not jump, and a remembered result for the key is shown at once.
 */
const useResource = <T,>(key: string, load: () => Promise<T>): Resource<T> => {
  const loadRef = useRef(load);
  loadRef.current = load;
  const requestRef = useRef(0);
  const keyRef = useRef(key);
  keyRef.current = key;
  const [data, setData] = useState<T | undefined>(cache.get<T>(key));
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);

  const reload = useCallback(async () => {
    const request = ++requestRef.current;
    const requestKey = keyRef.current;
    setLoading(true);
    try {
      const result = await loadRef.current();
      cache.set(requestKey, result);
      if (request === requestRef.current) {
        setData(result);
        setError(null);
      }
    } catch (caught) {
      if (request === requestRef.current) {
        setError(errorMessage(caught));
      }
    } finally {
      if (request === requestRef.current) {
        setLoading(false);
      }
    }
  }, []);

  useEffect(() => {
    // A key seen before shows its remembered result while it reloads.
    if (cache.has(key)) {
      setData(cache.get<T>(key));
    }
    reload();
  }, [key, reload]);

  return { data, error, loading, reload };
};

export type { Resource };
export { useResource };
