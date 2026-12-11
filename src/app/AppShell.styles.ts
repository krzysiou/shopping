import styled from 'styled-components';

import { color, radius, sidebarWidth } from '@/app/theme/theme';

const Shell = styled.div<{ $sidebarHidden: boolean; $basket: boolean }>`
  display: grid;
  grid-template-rows: minmax(0, 1fr);
  grid-template-columns:
    ${({ $sidebarHidden }) => ($sidebarHidden ? '0px' : sidebarWidth)}
    minmax(0, 1fr)
    ${({ $basket }) => ($basket ? 'clamp(250px, 22vw, 320px)' : '')};
  height: 100%;
`;

const SidebarSlot = styled.div`
  min-width: 0;
  min-height: 0;
  overflow: hidden;
`;

const ShowSidebarButton = styled.button.attrs({ type: 'button' })`
  position: fixed;
  bottom: 14px;
  left: 14px;
  z-index: 40;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 30px;
  height: 30px;
  color: ${color.textMuted};
  background: transparent;
  border: 0;
  border-radius: ${radius.sm};

  &:hover {
    color: ${color.text};
    background: ${color.surfaceHover};
  }
`;

const Main = styled.main`
  position: relative;
  min-width: 0;
  min-height: 0;
`;

const DragStrip = styled.div`
  position: absolute;
  inset: 0 0 auto;
  z-index: 5;
  height: 28px;
`;

const MainScroll = styled.div`
  height: 100%;
  overflow-y: scroll;
  scrollbar-gutter: stable;
`;

export { DragStrip, Main, MainScroll, Shell, ShowSidebarButton, SidebarSlot };
