import styled, { css } from 'styled-components';

import { color, ease, radius, shadow, sidebarWidth } from '@/app/theme/theme';

const activeItem = css`
  color: ${color.accentText};
  background: ${color.accentSoft};
`;

const Aside = styled.aside`
  display: flex;
  flex-direction: column;
  width: ${sidebarWidth};
  height: 100%;
  min-height: 0;
  background: ${color.bgSidebar};
  border-right: 1px solid ${color.border};
`;

const Brand = styled.div`
  display: flex;
  gap: 10px;
  align-items: center;
  height: 84px;
  padding: 38px 20px 10px;

  img {
    width: 28px;
    height: 28px;
  }
`;

const BrandName = styled.span`
  font-size: 17px;
  font-weight: 700;
  letter-spacing: -0.02em;
`;

const NavList = styled.nav`
  display: flex;
  flex: 1;
  flex-direction: column;
  gap: 2px;
  min-height: 0;
  padding: 10px 12px;
  overflow-y: auto;

  > button {
    flex-shrink: 0;
  }
`;

const Section = styled.div`
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 0 0 10px;
  margin-top: 16px;

  h2 {
    font-size: 11px;
    font-weight: 700;
    color: ${color.textMuted};
    text-transform: uppercase;
    letter-spacing: 0.08em;
  }
`;

const ListName = styled.span`
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
`;

const SyncBar = styled.div<{ $percent: number }>`
  height: 4px;
  overflow: hidden;
  background: ${color.surfaceHover};
  border-radius: ${radius.pill};

  &::after {
    display: block;
    width: ${({ $percent }) => $percent}%;
    height: 100%;
    content: "";
    background: ${color.accent};
    transition: width 0.25s ${ease};
  }
`;

const NavItem = styled.button.attrs({ type: 'button' })<{ $active: boolean }>`
  display: flex;
  gap: 10px;
  align-items: center;
  width: 100%;
  padding: 8px 10px;
  font-weight: 560;
  color: ${color.textMuted};
  text-align: left;
  background: transparent;
  border: 0;
  border-radius: ${radius.sm};
  transition: background-color 0.12s ${ease}, color 0.12s ${ease};

  &:hover {
    background: ${color.sidebarHover};
  }

  &:focus-visible {
    outline: 2px solid ${color.accent};
    outline-offset: -2px;
  }

  ${({ $active }) => ($active ? activeItem : '')}
`;

const Footer = styled.div`
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 12px;
  border-top: 1px solid ${color.border};
`;

const FooterRow = styled.div`
  display: flex;
  gap: 2px;
  align-items: center;
`;

/**
 * When products and promotions were last downloaded. It is also the button that
 * downloads them again: on hover the status turns into the action.
 */
const SyncPill = styled.button.attrs({ type: 'button' })<{ $tone: 'ok' | 'busy' | 'error' | 'idle' }>`
  display: flex;
  gap: 8px;
  align-items: center;
  width: 100%;
  padding: 8px 10px;

  /* The Settings row below has no visible box, so what you see under it is its
     icon, 22px from the window edge. This puts the pill as far from the divider. */
  margin-top: 10px;
  font-size: 12.5px;
  font-weight: 560;
  color: ${({ $tone }) => ($tone === 'error' ? color.danger : color.textMuted)};
  text-align: left;
  cursor: pointer;
  background: ${color.surface};
  border: 1px solid ${({ $tone }) => ($tone === 'error' ? color.danger : color.border)};
  border-radius: ${radius.sm};
  box-shadow: ${shadow.sm};
  transition: border-color 0.12s ${ease}, color 0.12s ${ease}, background-color 0.12s ${ease};

  .icon {
    flex-shrink: 0;
    color: ${({ $tone }) => ($tone === 'error' ? color.danger : $tone === 'idle' ? color.textFaint : color.accent)};
  }

  .label {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .action {
    display: none;
  }

  &:hover:not(:disabled) {
    color: ${color.accentText};
    background: ${color.accentSoft};
    border-color: ${color.accent};

    .status {
      display: none;
    }

    .action {
      display: inline;
    }
  }

  &:focus-visible {
    outline: 2px solid ${color.accent};
    outline-offset: 2px;
  }

  &:disabled {
    cursor: progress;
  }
`;

const Count = styled.span`
  flex-shrink: 0;
  min-width: 22px;
  padding: 0 7px;
  margin-left: auto;
  font-size: 11px;
  font-weight: 700;
  color: ${color.textMuted};
  text-align: center;
  background: ${color.sidebarHover};
  border-radius: ${radius.pill};
`;

export { Aside, Brand, BrandName, Count, Footer, FooterRow, ListName, NavItem, NavList, Section, SyncBar, SyncPill };
