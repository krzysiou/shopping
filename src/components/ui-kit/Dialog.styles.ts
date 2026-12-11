import styled from 'styled-components';

import { color, ease, radius, rise, shadow } from '@/app/theme/theme';

const Backdrop = styled.div`
  position: fixed;
  inset: 0;
  z-index: 60;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 24px;
  background: ${color.overlay};
  backdrop-filter: blur(4px);
`;

const Panel = styled.div`
  display: flex;
  flex-direction: column;
  gap: 18px;
  width: min(480px, 100%);
  max-height: 100%;
  padding: 24px;
  overflow-y: auto;
  background: ${color.surface};
  border: 1px solid ${color.border};
  border-radius: ${radius.lg};
  box-shadow: ${shadow.lg};
  animation: ${rise} 0.18s ${ease};
`;

const DialogHead = styled.div`
  display: flex;
  flex-direction: column;
  gap: 4px;

  p {
    font-size: 12.5px;
    color: ${color.textMuted};
    overflow-wrap: anywhere;
  }
`;

const DialogActions = styled.div`
  display: flex;
  gap: 8px;
  align-items: center;
  justify-content: flex-end;
`;

const Spread = styled.div`
  flex: 1;
`;

export { Backdrop, DialogActions, DialogHead, Panel, Spread };
