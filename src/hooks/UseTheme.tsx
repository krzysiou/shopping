import { useEffect } from 'react';
import { getCurrentWindow } from '@tauri-apps/api/window';

import type { Density, ThemePreference } from '@/services/tauri-bridge/types';

const DARK_QUERY = '(prefers-color-scheme: dark)';

/**
 * Applies the theme preference (`data-theme`) and the density
 * (`data-density`) to the document and the theme to the native window chrome,
 * following the system setting when set to "system".
 */
const useTheme = (preference: ThemePreference, density: Density): void => {
  useEffect(() => {
    document.documentElement.dataset.density = density;
  }, [density]);

  useEffect(() => {
    const media = window.matchMedia(DARK_QUERY);
    const apply = () => {
      const resolved = preference === 'system' ? (media.matches ? 'dark' : 'light') : preference;
      document.documentElement.dataset.theme = resolved;
    };
    apply();
    getCurrentWindow()
      .setTheme(preference === 'system' ? null : preference)
      .catch(() => undefined);
    media.addEventListener('change', apply);
    return () => media.removeEventListener('change', apply);
  }, [preference]);
};

export { useTheme };
