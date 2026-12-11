/**
 * Remembers the last result per key, dropping the least recently stored ones
 * beyond `limit`.
 */
const createResultCache = (limit: number) => {
  const entries = new Map<string, unknown>();

  return {
    has: (key: string): boolean => entries.has(key),
    get: <T>(key: string): T | undefined => entries.get(key) as T | undefined,
    set: (key: string, value: unknown): void => {
      entries.delete(key);
      entries.set(key, value);
      if (entries.size > limit) {
        const oldest = entries.keys().next().value;
        if (oldest !== undefined) {
          entries.delete(oldest);
        }
      }
    },
  };
};

export { createResultCache };
