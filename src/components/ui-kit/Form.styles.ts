import styled, { css } from 'styled-components';

import { color, radius, shadow } from '@/app/theme/theme';

const field = css`
  min-width: 0;
  outline: none;
  background: ${color.surface};
  border: 1px solid ${color.borderStrong};
  border-radius: ${radius.sm};

  &:focus {
    border-color: ${color.accent};
    box-shadow: 0 0 0 3px ${color.accentSoft};
  }

  &:focus-visible {
    outline: none;
  }
`;

const Input = styled.input`
  ${field}
  width: 100%;
  height: 34px;
  padding: 0 10px;
`;

const Field = styled.div`
  display: flex;
  flex-direction: column;
  gap: 6px;
`;

const FieldLabel = styled.span`
  font-size: 12.5px;
  font-weight: 600;
  color: ${color.textMuted};
`;

const CheckRow = styled.label`
  display: flex;
  gap: 10px;
  align-items: center;

  input {
    width: 16px;
    height: 16px;
    margin: 0;
    accent-color: ${color.accent};
  }
`;

/** 34px tall in total, the same as inputs, dropdowns and the month picker. */
const Segmented = styled.div`
  display: inline-flex;
  gap: 2px;
  align-self: flex-start;
  padding: 3px;
  background: ${color.surfaceHover};
  border-radius: 10px;

  button {
    height: 28px;
    padding: 0 12px;
    font-weight: 560;
    color: ${color.textMuted};
    white-space: nowrap;
    background: transparent;
    border: 0;
    border-radius: 7px;
  }

  button[aria-pressed="true"] {
    color: ${color.text};
    background: ${color.surface};
    box-shadow: ${shadow.sm};
  }
`;

const Chip = styled.span<{ $tone?: 'accent' | 'muted' | 'warning' }>`
  display: inline-flex;
  gap: 4px;
  align-items: center;
  padding: 2px 9px;
  font-size: 11.5px;
  font-weight: 600;
  color: ${({ $tone }) => ($tone === 'accent' ? color.accentText : $tone === 'warning' ? color.warning : color.textMuted)};
  white-space: nowrap;
  background: ${({ $tone }) => ($tone === 'accent' ? color.accentSoft : $tone === 'warning' ? color.warningSoft : color.surfaceHover)};
  border-radius: 20px;
`;

export { CheckRow, Chip, Field, FieldLabel, Input, Segmented };
