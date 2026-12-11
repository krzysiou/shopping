import styled from 'styled-components';

import { color, density, radius } from '@/app/theme/theme';

const Panel = styled.aside`
  display: flex;
  flex-direction: column;
  min-height: 0;
  background: ${color.surface};
  border-left: 1px solid ${color.border};
`;

const Head = styled.header`
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 36px 14px 14px;
  border-bottom: 1px solid ${color.border};
`;

const Title = styled.div`
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding-left: 2px;
`;

const Items = styled.div`
  flex: 1;
  min-height: 0;
  padding: 4px 14px;
  overflow-y: auto;
`;

const Row = styled.div`
  display: grid;
  grid-template-columns: 52px minmax(0, 1fr);
  gap: 10px;
  padding: ${density.rowY} 0;
  border-bottom: 1px solid ${color.border};

  &:last-child {
    border-bottom: 0;
  }
`;

const Thumb = styled.div`
  display: flex;
  align-items: center;
  justify-content: center;
  width: 52px;
  height: 52px;
  overflow: hidden;
  background: ${color.surface2};
  border-radius: ${radius.sm};

  img {
    width: 100%;
    height: 100%;
    object-fit: contain;
  }
`;

const RowText = styled.div`
  display: flex;
  flex-direction: column;
  gap: 3px;
  align-items: flex-start;
  min-width: 0;

  > span {
    display: -webkit-box;
    overflow: hidden;
    -webkit-line-clamp: 2;
    font-size: 12.5px;
    font-weight: 600;
    line-height: 1.35;
    -webkit-box-orient: vertical;
  }
`;

const Empty = styled.div`
  display: flex;
  flex-direction: column;
  gap: 10px;
  align-items: center;
  padding: 40px 8px;
  font-size: 12.5px;
  color: ${color.textFaint};
  text-align: center;
`;

const Foot = styled.footer`
  display: flex;
  padding: 0 14px 14px;

  button {
    flex: 1;
  }
`;

export { Empty, Foot, Head, Items, Panel, Row, RowText, Thumb, Title };
