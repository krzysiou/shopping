import styled from 'styled-components';

import { color, ease, radius, shadow } from '@/app/theme/theme';

const CardGrid = styled.div`
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(190px, 1fr));
  gap: 14px;
`;

const Tile = styled.article<{ $onList: boolean; $highlighted: boolean }>`
  position: relative;
  display: flex;
  flex-direction: column;
  gap: 6px;
  min-width: 0;
  padding: 10px;
  background: ${color.surface};
  border: 1px solid ${({ $onList, $highlighted }) => ($onList || $highlighted ? color.accent : color.border)};
  border-radius: ${radius.lg};
  box-shadow: ${({ $highlighted }) => ($highlighted ? `0 0 0 3px ${color.accentSoft}` : shadow.sm)};
  transition: box-shadow 0.15s ${ease}, border-color 0.15s ${ease};

  &:hover {
    box-shadow: ${shadow.md};
  }
`;

const Picture = styled.div`
  position: relative;
  display: flex;
  align-items: center;
  justify-content: center;
  aspect-ratio: 1;
  overflow: hidden;
  background: ${color.surface2};
  border-radius: ${radius.md};

  img {
    width: 100%;
    height: 100%;
    object-fit: contain;
  }
`;

const Sticker = styled.span<{ $inline?: boolean }>`
  position: ${({ $inline }) => ($inline ? 'static' : 'absolute')};
  top: 6px;
  left: 6px;
  place-self: flex-start start;
  max-width: calc(100% - 12px);
  padding: 2px 8px;
  overflow: hidden;
  text-overflow: ellipsis;
  font-size: 11px;
  font-weight: 750;
  line-height: 1.6;
  color: ${color.onPromo};
  text-transform: uppercase;
  white-space: nowrap;
  background: ${color.promo};
  border-radius: ${radius.sm};
  box-shadow: ${shadow.sm};
`;

const Name = styled.h3`
  display: -webkit-box;
  min-height: 2.8em;
  overflow: hidden;
  -webkit-line-clamp: 2;
  font-size: 13px;
  font-weight: 600;
  line-height: 1.4;
  -webkit-box-orient: vertical;
`;

const Price = styled.div`
  display: flex;
  flex-direction: column;
  gap: 1px;
  font-size: 11.5px;
  font-variant-numeric: tabular-nums;
  line-height: 1.35;

  strong {
    font-size: 19px;
    color: ${color.promoText};
  }

  b {
    color: ${color.promoText};
  }

  em {
    font-size: 12.5px;
    font-style: normal;
    font-weight: 650;
  }

  s,
  small {
    font-size: 11.5px;
    color: ${color.textMuted};
  }
`;

const Amounts = styled.div`
  display: flex;
  flex-wrap: wrap;
  gap: 0 8px;
  align-items: baseline;
  min-height: 26px;
`;

/* Pinned to the bottom with the button, so both line up across a row. An
   offer for a single day is boxed, as it is easy to miss. */
const When = styled.div<{ $oneDay: boolean; $upcoming: boolean }>`
  min-height: 20px;
  margin-top: auto;
  font-size: 11.5px;
  font-weight: ${({ $oneDay, $upcoming }) => ($oneDay || $upcoming ? 700 : 500)};
  color: ${({ $oneDay, $upcoming }) => ($oneDay || $upcoming ? color.warning : color.textMuted)};

  span {
    display: inline-block;
    padding: ${({ $oneDay }) => ($oneDay ? '1px 6px' : '1px 0')};
    background: ${({ $oneDay }) => ($oneDay ? color.warningSoft : 'transparent')};
    border-radius: ${radius.sm};
  }
`;

/* Covers the whole card to open its details; the buttons sit above it. */
const OpenDetails = styled.button.attrs({ type: 'button' })`
  position: absolute;
  inset: 0;
  z-index: 1;
  background: transparent;
  border: 0;
  border-radius: inherit;
`;

const Foot = styled.div`
  position: relative;
  z-index: 2;
  display: flex;
`;

const AddButton = styled.button.attrs({ type: 'button' })`
  display: inline-flex;
  gap: 6px;
  align-items: center;
  justify-content: center;
  width: 100%;
  height: 34px;
  font-weight: 650;
  color: ${color.onAccent};
  background: ${color.accent};
  border: 0;
  border-radius: ${radius.pill};

  &:hover {
    background: ${color.accentHover};
  }
`;

/* The same card lying down, for the narrow column beside a leaflet page. */
const RowTile = styled(Tile)`
  display: grid;
  grid-template-columns: 96px minmax(0, 1fr);
  grid-auto-flow: row;
  column-gap: 12px;
  align-content: start;

  > * {
    grid-column: 2;
  }

  > ${Picture} {
    grid-row: 1 / span 4;
    grid-column: 1;
    align-self: start;
  }

  > ${Name} {
    min-height: 0;
  }

  > ${OpenDetails} {
    grid-column: 1 / -1;
  }

  > ${Foot} {
    grid-column: 1 / -1;
    margin-top: 4px;
  }
`;

const RowList = styled.div`
  display: flex;
  flex-direction: column;
  gap: 10px;
`;

export { AddButton, Amounts, CardGrid, Foot, Name, OpenDetails, Picture, Price, RowList, RowTile, Sticker, Tile, When };
