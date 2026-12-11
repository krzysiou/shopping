import styled from 'styled-components';

import { color, ease, radius, rise, shadow } from '@/app/theme/theme';

const Toast = styled.div<{ $failed: boolean }>`
  position: fixed;
  bottom: 18px;
  left: 50%;
  z-index: 80;
  display: flex;
  gap: 14px;
  align-items: center;
  max-width: min(560px, 90vw);
  padding: 8px 10px 8px 18px;
  font-weight: 560;
  color: ${({ $failed }) => ($failed ? color.danger : color.text)};
  background: ${color.surface};
  border: 1px solid ${({ $failed }) => ($failed ? color.danger : color.borderStrong)};
  border-radius: ${radius.pill};
  box-shadow: ${shadow.lg};
  translate: -50% 0;
  animation: ${rise} 0.18s ${ease};

  > span {
    padding: 4px 8px 4px 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
`;

const ToastAction = styled.button.attrs({ type: 'button' })`
  flex-shrink: 0;
  padding: 4px 14px;
  font-weight: 700;
  color: ${color.accentText};
  background: ${color.accentSoft};
  border: 0;
  border-radius: ${radius.pill};
`;

export { Toast, ToastAction };
