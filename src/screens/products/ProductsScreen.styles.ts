import styled from 'styled-components';

import { color, density, ease, radius, shadow } from '@/app/theme/theme';

/* Search and the choice of leaflet stay within reach while products scroll. */
const FilterBar = styled.div`
  position: sticky;
  top: 0;
  z-index: 4;
  display: flex;
  flex-direction: column;
  padding: 12px 0 10px;
  margin-top: -12px;
  background: ${color.bg};
`;

const FilterRow = styled.div`
  display: flex;
  gap: 8px;

  > button {
    flex-shrink: 0;
    max-width: 240px;
  }
`;

const Search = styled.div`
  position: relative;
  display: flex;
  flex: 1;
  align-items: center;
  min-width: 0;

  > svg {
    position: absolute;
    left: 10px;
    color: ${color.textFaint};
  }

  input {
    padding: 0 36px 0 32px;
  }

  > button {
    position: absolute;
    right: 2px;
    height: 30px;
  }
`;

/* Every category is in sight: a hidden sideways scroll is easy to miss. */
const Chips = styled.div`
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  padding: 2px 0 8px;

  button {
    display: inline-flex;
    gap: 6px;
    align-items: center;
    height: 30px;
    padding: 0 12px;
    font-size: 12.5px;
    font-weight: 600;
    white-space: nowrap;
    background: ${color.surface};
    border: 1px solid ${color.border};
    border-radius: ${radius.pill};
    transition: background-color 0.12s ${ease}, border-color 0.12s ${ease};
  }

  button:hover {
    border-color: ${color.borderStrong};
  }

  button[aria-pressed="true"] {
    color: ${color.onAccent};
    background: ${color.accent};
    border-color: ${color.accent};
  }

  small {
    font-weight: 500;
    opacity: 0.7;
  }
`;

const Count = styled.div`
  display: flex;
  flex-wrap: wrap;
  gap: 4px 16px;
  justify-content: space-between;
  margin: 4px 0 12px;
  font-size: 12.5px;
  color: ${color.textMuted};
`;

const More = styled.div`
  display: flex;
  justify-content: center;
  padding: 20px 0 4px;
`;

const Leaflets = styled.div`
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
  gap: ${density.gap};
`;

const LeafletCard = styled.button.attrs({ type: 'button' })<{ $dimmed: boolean }>`
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding: 10px 10px 14px;
  text-align: left;
  background: ${color.surface};
  border: 1px solid ${color.border};
  border-radius: ${radius.lg};
  box-shadow: ${shadow.sm};
  opacity: ${({ $dimmed }) => ($dimmed ? 0.55 : 1)};
  transition: box-shadow 0.15s ${ease}, transform 0.15s ${ease};

  &:hover {
    box-shadow: ${shadow.md};
    transform: translateY(-2px);
  }

  img {
    width: 100%;
    aspect-ratio: 2 / 3;
    object-fit: cover;
    object-position: top;
    background: ${color.surface2};
    border-radius: ${radius.md};
  }
`;

export { Chips, Count, FilterBar, FilterRow, LeafletCard, Leaflets, More, Search };
