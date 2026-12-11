import styled from 'styled-components';

import { color, radius } from '@/app/theme/theme';
import { Card } from '@/components/ui-kit/Layout.styles';

const SettingsCard = styled(Card)`
  display: flex;
  flex-direction: column;
  margin-bottom: 16px;

  h2 {
    margin-bottom: 4px;
  }
`;

const SettingRow = styled.div`
  display: flex;
  gap: 24px;
  align-items: center;
  justify-content: space-between;
  padding: 14px 0;
  border-bottom: 1px solid ${color.border};

  &:last-child {
    padding-bottom: 0;
    border-bottom: 0;
  }
`;

const SettingText = styled.div`
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
  overflow-wrap: anywhere;
`;

const SettingLabel = styled.div`
  font-weight: 600;
`;

const SettingControl = styled.div`
  display: flex;
  flex-shrink: 0;
  gap: 8px;
  align-items: center;
  justify-content: flex-end;
  max-width: 62%;

  input {
    min-width: 280px;
  }
`;

const Swatches = styled.div`
  display: flex;
  gap: 8px;
`;

const SwatchButton = styled.button.attrs({ type: 'button' })<{ $color: string; $selected: boolean }>`
  width: 26px;
  height: 26px;
  background: ${({ $color }) => $color};
  border: 2px solid ${color.surface};
  border-radius: 50%;
  box-shadow: 0 0 0 ${({ $selected }) => ($selected ? '2px' : '1px')} ${({ $selected }) => ($selected ? color.text : color.borderStrong)};
`;

const FontSample = styled.button.attrs({ type: 'button' })<{ $selected: boolean; $stack: string }>`
  padding: 6px 12px;
  font-family: ${({ $stack }) => $stack};
  font-size: 14px;
  color: ${({ $selected }) => ($selected ? color.accentText : color.text)};
  background: ${({ $selected }) => ($selected ? color.accentSoft : color.surface)};
  border: 1px solid ${({ $selected }) => ($selected ? color.accent : color.borderStrong)};
  border-radius: ${radius.sm};
`;

const Hint = styled.p`
  max-width: 62ch;
  margin-top: 4px;
  font-size: 12.5px;
  color: ${color.textMuted};
`;

export {
  FontSample,
  Hint,
  SettingControl,
  SettingLabel,
  SettingRow,
  SettingsCard,
  SettingText,
  SwatchButton,
  Swatches,
};
