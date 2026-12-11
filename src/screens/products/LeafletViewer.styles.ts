import styled from 'styled-components';

import { color, density, ease, radius, shadow } from '@/app/theme/theme';

const ViewerHeader = styled.header`
  display: flex;
  gap: 12px;
  align-items: center;
  margin-bottom: 18px;

  > div:first-of-type {
    flex: 1;
    min-width: 0;
  }

  h1 {
    overflow: hidden;
    text-overflow: ellipsis;
    font-size: 20px;
    white-space: nowrap;
  }

  p {
    color: ${color.textMuted};
  }
`;

const Pager = styled.div`
  display: flex;
  flex-shrink: 0;
  gap: 4px;
  align-items: center;
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
`;

/* The page stays in sight while the cards beside it scroll. */
const Viewer = styled.div`
  display: grid;
  grid-template-columns: minmax(0, 3fr) minmax(270px, 2fr);
  gap: ${density.gap};
  align-items: start;
`;

const PageFrame = styled.div`
  position: sticky;
  top: 20px;
  overflow: hidden;
  background: ${color.surface2};
  border: 1px solid ${color.border};
  border-radius: ${radius.lg};
  box-shadow: ${shadow.md};

  img {
    display: block;
    width: 100%;
    min-height: 200px;
  }
`;

const Hotspot = styled.button.attrs({ type: 'button' })<{ $active: boolean }>`
  position: absolute;
  padding: 0;
  background: ${({ $active }) => ($active ? color.accentSoft : 'transparent')};
  border: 3px solid ${({ $active }) => ($active ? color.accent : 'transparent')};
  border-radius: ${radius.sm};
  transition: background-color 0.12s ${ease}, border-color 0.12s ${ease};
`;

export { Hotspot, PageFrame, Pager, Viewer, ViewerHeader };
