import type { RefObject } from 'react';

import { useEffect, useRef } from 'react';

const FOCUSABLE = 'button:not(:disabled), input:not(:disabled), textarea, select, a[href], [tabindex="0"]';

/**
 * What a modal needs: Escape closes it, Tab stays inside it, and the focus goes
 * back to where it was once it is gone.
 */
const useModal = <T extends HTMLElement>(onClose: () => void): RefObject<T | null> => {
  const panel = useRef<T>(null);
  const close = useRef(onClose);
  close.current = onClose;

  useEffect(() => {
    const opener = document.activeElement as HTMLElement | null;
    if (!panel.current?.contains(document.activeElement)) {
      panel.current?.querySelector<HTMLElement>(FOCUSABLE)?.focus();
    }

    const onKey = (event: KeyboardEvent) => {
      if (event.key === 'Escape' && !event.defaultPrevented) {
        close.current();
        return;
      }
      if (event.key !== 'Tab' || !panel.current) {
        return;
      }
      const found = [...panel.current.querySelectorAll<HTMLElement>(FOCUSABLE)];
      const first = found[0];
      const last = found[found.length - 1];
      const inside = panel.current.contains(document.activeElement);
      if (event.shiftKey && (document.activeElement === first || !inside)) {
        event.preventDefault();
        last?.focus();
      } else if (!event.shiftKey && (document.activeElement === last || !inside)) {
        event.preventDefault();
        first?.focus();
      }
    };
    window.addEventListener('keydown', onKey);
    return () => {
      window.removeEventListener('keydown', onKey);
      opener?.focus();
    };
  }, []);

  return panel;
};

export { useModal };
