import { useEffect, useRef } from 'react';

/**
 * Runs `action` on ⌘ + `key`.
 */
const useShortcut = (key: string, action: () => void): void => {
  const latest = useRef(action);
  latest.current = action;

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.metaKey && !event.shiftKey && !event.altKey && event.key.toLowerCase() === key) {
        event.preventDefault();
        latest.current();
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [key]);
};

export { useShortcut };
