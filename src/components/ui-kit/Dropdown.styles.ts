import styled from 'styled-components';

import { color, ease, radius, rise, shadow } from '@/app/theme/theme';

const Trigger = styled.button.attrs({ type: 'button' })<{ $plain: boolean }>`
  display: inline-flex;
  gap: 8px;
  align-items: center;
  justify-content: ${({ $plain }) => ($plain ? 'center' : 'space-between')};
  min-width: ${({ $plain }) => ($plain ? '0' : '150px')};
  max-width: 100%;
  height: ${({ $plain }) => ($plain ? '32px' : '34px')};
  padding: ${({ $plain }) => ($plain ? '0 6px' : '0 8px 0 10px')};
  font-weight: ${({ $plain }) => ($plain ? 600 : 'inherit')};
  color: ${color.text};
  text-align: ${({ $plain }) => ($plain ? 'center' : 'left')};
  cursor: pointer;
  background: ${({ $plain }) => ($plain ? 'transparent' : color.surface)};
  border: ${({ $plain }) => ($plain ? '0' : `1px solid ${color.borderStrong}`)};
  border-radius: ${({ $plain }) => ($plain ? '0' : radius.sm)};
  transition: border-color 0.12s ${ease}, background-color 0.12s ${ease}, box-shadow 0.12s ${ease};

  &:hover {
    background: ${color.surfaceHover};
  }

  &:focus-visible {
    outline: none;
    border-color: ${color.accent};
    box-shadow: ${({ $plain }) => ($plain ? `inset 0 0 0 2px ${color.accent}` : `0 0 0 3px ${color.accentSoft}`)};
  }

  &[aria-expanded="true"] {
    border-color: ${({ $plain }) => ($plain ? 'transparent' : color.accent)};
  }

  .label {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .chevron {
    flex-shrink: 0;
    color: ${color.textFaint};
  }
`;

const List = styled.div`
  position: fixed;
  z-index: 100;
  max-width: calc(100vw - 16px);
  padding: 4px;
  overflow-y: auto;
  scrollbar-gutter: stable;
  overscroll-behavior: contain;
  background: ${color.surface};
  border: 1px solid ${color.borderStrong};
  border-radius: ${radius.md};
  box-shadow: ${shadow.lg};
  animation: ${rise} 0.12s ${ease};
`;

const Option = styled.div`
  display: flex;
  gap: 10px;
  align-items: center;
  justify-content: space-between;
  min-height: 32px;
  padding: 6px 10px;
  cursor: pointer;
  border-radius: ${radius.sm};

  &[data-active="true"] {
    background: ${color.surfaceHover};
  }

  &[aria-selected="true"] {
    font-weight: 600;
    color: ${color.accentText};
  }

  .check {
    flex-shrink: 0;
  }
`;

const Empty = styled.div`
  padding: 8px 10px;
  color: ${color.textFaint};
`;

export { Empty, List, Option, Trigger };
