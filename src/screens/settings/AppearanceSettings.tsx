import type { MessageKey } from '@/i18n/translate';
import type { Density, Settings, ThemePreference } from '@/services/tauri-bridge/types';

import { FONTS } from '@/app/theme/fonts';
import { PALETTES } from '@/app/theme/palettes';
import { Segmented } from '@/components/ui-kit/Form.styles';
import { Row } from '@/components/ui-kit/Layout.styles';
import { Text } from '@/components/ui-kit/Text.styles';
import { useI18n } from '@/i18n/I18n';
import {
  FontSample,
  SettingControl,
  SettingLabel,
  SettingRow,
  SettingsCard,
  SettingText,
  SwatchButton,
  Swatches,
} from '@/screens/settings/SettingsScreen.styles';

const THEMES: { value: ThemePreference; label: MessageKey }[] = [
  { value: 'system', label: 'theme.system' },
  { value: 'light', label: 'theme.light' },
  { value: 'dark', label: 'theme.dark' },
];

const DENSITIES: { value: Density; label: MessageKey }[] = [
  { value: 'comfortable', label: 'appearance.comfortable' },
  { value: 'compact', label: 'appearance.compact' },
];

type Props = {
  settings: Settings;
  onChange: (patch: Partial<Settings>) => void;
};

/**
 * Theme, accent color, font and density. Changes apply immediately.
 */
const AppearanceSettings = ({ settings, onChange }: Props) => {
  const { t } = useI18n();

  return (
    <SettingsCard>
      <h2>{t('appearance.title')}</h2>

      <SettingRow>
        <SettingText>
          <SettingLabel>{t('appearance.theme')}</SettingLabel>
          <Text $tone="muted" $size="sm">
            {t('appearance.themeHint')}
          </Text>
        </SettingText>
        <SettingControl>
          <Segmented>
            {THEMES.map(theme => (
              <button
                key={theme.value}
                type="button"
                aria-pressed={settings.theme === theme.value}
                onClick={() => onChange({ theme: theme.value })}
              >
                {t(theme.label)}
              </button>
            ))}
          </Segmented>
        </SettingControl>
      </SettingRow>

      <SettingRow>
        <SettingText>
          <SettingLabel>{t('appearance.accent')}</SettingLabel>
        </SettingText>
        <SettingControl>
          <Swatches role="radiogroup" aria-label={t('appearance.accent')}>
            {PALETTES.map(palette => (
              <SwatchButton
                key={palette.id}
                $color={palette.swatch}
                $selected={settings.palette === palette.id}
                role="radio"
                aria-checked={settings.palette === palette.id}
                aria-label={t(`palette.${palette.id}` as MessageKey)}
                title={t(`palette.${palette.id}` as MessageKey)}
                onClick={() => onChange({ palette: palette.id })}
              />
            ))}
          </Swatches>
        </SettingControl>
      </SettingRow>

      <SettingRow>
        <SettingText>
          <SettingLabel>{t('appearance.font')}</SettingLabel>
          <Text $tone="muted" $size="sm">
            {t('appearance.fontHint')}
          </Text>
        </SettingText>
        <SettingControl>
          <Row $gap={6}>
            {FONTS.map(font => (
              <FontSample
                key={font.id}
                $stack={font.stack}
                $selected={settings.font === font.id}
                aria-pressed={settings.font === font.id}
                onClick={() => onChange({ font: font.id })}
              >
                {t(`font.${font.id}` as MessageKey)}
              </FontSample>
            ))}
          </Row>
        </SettingControl>
      </SettingRow>

      <SettingRow>
        <SettingText>
          <SettingLabel>{t('appearance.density')}</SettingLabel>
          <Text $tone="muted" $size="sm">
            {t('appearance.densityHint')}
          </Text>
        </SettingText>
        <SettingControl>
          <Segmented>
            {DENSITIES.map(density => (
              <button
                key={density.value}
                type="button"
                aria-pressed={settings.density === density.value}
                onClick={() => onChange({ density: density.value })}
              >
                {t(density.label)}
              </button>
            ))}
          </Segmented>
        </SettingControl>
      </SettingRow>
    </SettingsCard>
  );
};

export { AppearanceSettings };
