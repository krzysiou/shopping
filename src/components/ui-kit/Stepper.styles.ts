import styled from 'styled-components';

import { color, radius } from '@/app/theme/theme';

const StepperBox = styled.div<{ $wide: boolean }>`
  display: inline-flex;
  flex-shrink: 0;
  gap: 2px;
  align-items: center;
  justify-content: space-between;
  width: ${({ $wide }) => ($wide ? '100%' : 'auto')};
  height: 34px;
  padding: 2px;
  background: ${color.accentSoft};
  border-radius: ${radius.pill};

  button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 30px;
    height: 30px;
    padding: 0;
    color: ${color.accentText};
    background: ${color.surface};
    border: 0;
    border-radius: 50%;
  }

  button:disabled {
    opacity: 0.4;
  }

  span {
    min-width: 28px;
    padding: 0 4px;
    font-size: 13px;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
    color: ${color.accentText};
    text-align: center;
    white-space: nowrap;
  }
`;

export { StepperBox };
