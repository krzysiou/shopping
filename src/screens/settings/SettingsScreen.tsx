import { useState } from 'react';
import { FolderOpen, RefreshCw } from 'lucide-react';

import type { LanguagePreference } from '@/i18n/locale';
import type { MessageKey } from '@/i18n/translate';
import type { Settings } from '@/services/tauri-bridge/types';

import { useRefresh } from '@/app/state/Refresh';
import { Button } from '@/components/ui-kit/Button.styles';
import { ErrorBanner } from '@/components/ui-kit/Feedback';
import { Segmented } from '@/components/ui-kit/Form.styles';
import { Page, PageHeader } from '@/components/ui-kit/Layout.styles';
import { Text } from '@/components/ui-kit/Text.styles';
import { useResource } from '@/hooks/UseResource';
import { useI18n } from '@/i18n/I18n';
import { AppearanceSettings } from '@/screens/settings/AppearanceSettings';
import {
  SettingControl,
  SettingLabel,
  SettingRow,
  SettingsCard,
  SettingText,
} from '@/screens/settings/SettingsScreen.styles';
import { api, errorMessage } from '@/services/tauri-bridge/commands';
import { relativeTime } from '@/utils/dates';

const LANGUAGES: { value: LanguagePreference; label: MessageKey }[] = [
  { value: 'system', label: 'settings.language.system' },
  { value: 'en', label: 'settings.language.en' },
  { value: 'pl', label: 'settings.language.pl' },
];

type Props = {
  settings: Settings;
  onSettings: (settings: Settings) => Promise<void>;
};

/**
 * Appearance, language, the downloaded data and where it lives.
 */
const SettingsScreen = ({ settings, onSettings }: Props) => {
  const { t } = useI18n();
  const { progress, refresh } = useRefresh();
  const info = useResource(`app-info:${progress.revision}`, api.appInfo);
  const [error, setError] = useState<string | null>(null);

  const update = async (patch: Partial<Settings>) => {
    setError(null);
    try {
      await onSettings({ ...settings, ...patch });
    } catch (caught) {
      setError(errorMessage(caught));
    }
  };

  return (
    <Page $width="narrow">
      <PageHeader>
        <div>
          <h1>{t('settings.title')}</h1>
        </div>
      </PageHeader>

      {error ? <ErrorBanner>{error}</ErrorBanner> : null}

      <AppearanceSettings settings={settings} onChange={update} />

      <SettingsCard>
        <h2>{t('settings.general')}</h2>
        <SettingRow>
          <SettingText>
            <SettingLabel>{t('settings.language')}</SettingLabel>
            <Text $tone="muted" $size="sm">
              {t('settings.languageHint')}
            </Text>
          </SettingText>
          <SettingControl>
            <Segmented>
              {LANGUAGES.map(language => (
                <button
                  key={language.value}
                  type="button"
                  aria-pressed={settings.language === language.value}
                  onClick={() => update({ language: language.value })}
                >
                  {t(language.label)}
                </button>
              ))}
            </Segmented>
          </SettingControl>
        </SettingRow>
      </SettingsCard>

      <SettingsCard>
        <h2>{t('settings.data')}</h2>
        <SettingRow>
          <SettingText>
            <SettingLabel>{t('settings.catalog')}</SettingLabel>
            <Text $tone={progress.error ? 'danger' : 'muted'} $size="sm">
              {progress.error ??
                (info.data?.lastRefreshed
                  ? t('sync.updatedAgo', { time: relativeTime(info.data.lastRefreshed) })
                  : t('sync.never'))}
            </Text>
          </SettingText>
          <SettingControl>
            <Button onClick={refresh} disabled={progress.running}>
              <RefreshCw size={15} /> {progress.running ? t('sync.working') : t('sync.now')}
            </Button>
          </SettingControl>
        </SettingRow>
        <SettingRow>
          <SettingText>
            <SettingLabel>{t('settings.location')}</SettingLabel>
            <Text $tone="muted" $size="sm">
              {info.data?.dataDir ?? '…'}
            </Text>
          </SettingText>
          <SettingControl>
            <Button onClick={() => api.revealDataDir()}>
              <FolderOpen size={15} /> {t('settings.showInFinder')}
            </Button>
          </SettingControl>
        </SettingRow>
        <SettingRow>
          <SettingText>
            <SettingLabel>{t('settings.version')}</SettingLabel>
          </SettingText>
          <SettingControl>
            <Text $tone="muted">{info.data?.version ?? ''}</Text>
          </SettingControl>
        </SettingRow>
      </SettingsCard>
    </Page>
  );
};

export { SettingsScreen };
