import { Splash } from '@/app/App.styles';
import { AppShell } from '@/app/AppShell';
import { BasketProvider } from '@/app/state/Basket';
import { DetailsProvider } from '@/app/state/Details';
import { NavigationProvider } from '@/app/state/Navigation';
import { RefreshProvider } from '@/app/state/Refresh';
import { DEFAULT_FONT, findFont } from '@/app/theme/fonts';
import { GlobalStyles } from '@/app/theme/GlobalStyles';
import { DEFAULT_PALETTE, findPalette } from '@/app/theme/palettes';
import { Spinner } from '@/components/ui-kit/Feedback';
import { Text } from '@/components/ui-kit/Text.styles';
import { useSettings } from '@/hooks/UseSettings';
import { useTheme } from '@/hooks/UseTheme';
import { I18nProvider, useI18n } from '@/i18n/I18n';
import logo from '@/resources/icon.svg';

/**
 * Shown while the database starts, which takes a while the very first time.
 */
const Starting = ({ error }: { error: string | null }) => {
  const { t } = useI18n();
  return (
    <Splash data-tauri-drag-region>
      <img src={logo} alt="" />
      {error ? (
        <Text $tone="danger">{error}</Text>
      ) : (
        <Text $tone="muted">
          <Spinner size={14} /> {t('app.starting')}
        </Text>
      )}
    </Splash>
  );
};

/**
 * Root component: loads the settings and applies the appearance.
 */
const App = () => {
  const { settings, error, save } = useSettings();
  useTheme(settings?.theme ?? 'system', settings?.density ?? 'comfortable');

  return (
    <I18nProvider preference={settings?.language ?? 'system'}>
      <GlobalStyles
        $palette={findPalette(settings?.palette ?? DEFAULT_PALETTE)}
        $fontStack={findFont(settings?.font ?? DEFAULT_FONT).stack}
      />
      {settings ? (
        <NavigationProvider>
          <RefreshProvider>
            <BasketProvider>
              <DetailsProvider>
                <AppShell settings={settings} onSettings={save} />
              </DetailsProvider>
            </BasketProvider>
          </RefreshProvider>
        </NavigationProvider>
      ) : (
        <Starting error={error} />
      )}
    </I18nProvider>
  );
};

export { App };
