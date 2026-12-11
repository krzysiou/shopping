import styled from 'styled-components';

import { color, density, ease, radius, shadow } from '@/app/theme/theme';

const ListPage = styled.div`
  display: flex;
  flex-direction: column;
  gap: 12px;
  max-width: 860px;
  min-height: 100%;
  padding: 44px ${density.pagePad} 0;
  margin: 0 auto;
`;

const Header = styled.header`
  display: flex;
  flex-wrap: wrap;
  gap: 8px 12px;
  align-items: center;
`;

const NameInput = styled.input`
  flex: 1;
  min-width: 200px;
  padding: 2px 8px;
  margin-left: -9px;
  font-size: 24px;
  font-weight: 650;
  letter-spacing: -0.015em;
  background: transparent;
  border: 1px solid transparent;
  border-radius: ${radius.sm};

  &:hover {
    border-color: ${color.border};
  }

  &:focus {
    outline: none;
    background: ${color.surface};
    border-color: ${color.accent};
  }
`;

const Actions = styled.div`
  display: flex;
  gap: 4px;
  align-items: center;
`;

const Meta = styled.div`
  display: flex;
  flex-wrap: wrap;
  gap: 4px 16px;
  margin-top: -6px;
  font-size: 12.5px;
  color: ${color.textMuted};
`;

const Progress = styled.div<{ $value: number }>`
  flex-shrink: 0;
  height: 6px;
  overflow: hidden;
  background: ${color.surfaceHover};
  border-radius: ${radius.pill};

  &::after {
    display: block;
    width: ${({ $value }) => $value * 100}%;
    height: 100%;
    content: "";
    background: ${color.accent};
    transition: width 0.25s ${ease};
  }
`;

const AddRow = styled.div`
  display: flex;
  gap: 8px;
  align-items: center;

  > button {
    flex-shrink: 0;
    height: 42px;
  }
`;

const AddBox = styled.div`
  position: relative;
  display: flex;
  flex: 1;
  align-items: center;
  min-width: 0;

  > svg {
    position: absolute;
    left: 12px;
    color: ${color.textFaint};
  }

  > input {
    height: 42px;
    padding-left: 38px;
    font-size: 15px;
  }
`;

const Suggestions = styled.div`
  position: absolute;
  top: calc(100% + 4px);
  right: 0;
  left: 0;
  z-index: 20;
  max-height: 380px;
  padding: 4px;
  overflow-y: auto;
  background: ${color.surface};
  border: 1px solid ${color.borderStrong};
  border-radius: ${radius.md};
  box-shadow: ${shadow.lg};
`;

const Suggestion = styled.div`
  display: grid;
  grid-template-columns: 44px minmax(0, 1fr) auto;
  gap: 12px;
  align-items: center;
  padding: 6px 10px 6px 6px;
  cursor: pointer;
  border-radius: ${radius.sm};

  &:hover,
  &[aria-selected="true"] {
    background: ${color.surfaceHover};
  }

  .picture {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 44px;
    height: 44px;
    overflow: hidden;
    color: ${color.accentText};
    background: ${color.surface2};
    border-radius: ${radius.sm};
  }

  img {
    width: 100%;
    height: 100%;
    object-fit: contain;
  }

  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  strong {
    font-variant-numeric: tabular-nums;
    color: ${color.promoText};
  }
`;

const Card = styled.section`
  flex: 1;
  padding: 2px 10px 10px;
  background: ${color.surface};
  border: 1px solid ${color.border};
  border-radius: ${radius.lg};
  box-shadow: ${shadow.sm};
`;

const GroupTitle = styled.h3`
  display: flex;
  gap: 8px;
  align-items: center;
  justify-content: space-between;
  min-height: 40px;
  padding: 10px 8px 2px;
  font-size: 11.5px;
  font-weight: 700;
  color: ${color.textMuted};
  text-transform: uppercase;
  letter-spacing: 0.07em;
`;

const Item = styled.div<{ $checked: boolean }>`
  display: grid;
  grid-template-columns: auto 60px minmax(0, 1fr) 32px auto auto;
  gap: 10px;
  align-items: center;
  padding: ${density.rowY} 4px;
  border-radius: ${radius.sm};
  opacity: ${({ $checked }) => ($checked ? 0.55 : 1)};
  transition: opacity 0.15s ${ease};

  &:hover {
    background: ${color.surfaceHover};
  }
`;

/* A generous target: ticking things off is what a list is for. */
const Check = styled.label`
  display: flex;
  align-items: center;
  align-self: stretch;
  justify-content: center;
  width: 36px;
  cursor: pointer;

  input {
    width: 20px;
    height: 20px;
    margin: 0;
    accent-color: ${color.accent};
    cursor: pointer;
  }
`;

const Thumb = styled.div`
  display: flex;
  align-items: center;
  justify-content: center;
  width: 60px;
  height: 60px;
  overflow: hidden;
  background: ${color.surface2};
  border-radius: ${radius.sm};

  img {
    width: 100%;
    height: 100%;
    object-fit: contain;
  }
`;

const ItemText = styled.div<{ $checked: boolean }>`
  display: flex;
  flex-direction: column;
  min-width: 0;

  > span {
    font-weight: 600;
    line-height: 1.35;
    overflow-wrap: anywhere;
    text-decoration: ${({ $checked }) => ($checked ? 'line-through' : 'none')};
  }
`;

const Note = styled.input`
  width: 100%;
  padding: 0;
  font-size: 12px;
  color: ${color.textMuted};
  background: transparent;
  border: 0;

  &::placeholder {
    color: ${color.textFaint};
    opacity: 0;
  }

  &:focus {
    outline: none;
  }

  ${Item}:hover &::placeholder,
  &:focus::placeholder {
    opacity: 1;
  }
`;

export {
  Actions,
  AddBox,
  AddRow,
  Card,
  Check,
  GroupTitle,
  Header,
  Item,
  ItemText,
  ListPage,
  Meta,
  NameInput,
  Note,
  Progress,
  Suggestion,
  Suggestions,
  Thumb,
};
