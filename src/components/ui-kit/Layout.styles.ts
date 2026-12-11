import styled from 'styled-components';

import { color, density, radius, shadow } from '@/app/theme/theme';

/** Every screen with content uses the full width; only forms and empty states stay narrow. */
const PAGE_WIDTH = {
  narrow: '780px',
  default: '1360px',
};

const Page = styled.div<{ $width?: keyof typeof PAGE_WIDTH }>`
  max-width: ${({ $width }) => PAGE_WIDTH[$width ?? 'default']};
  padding: 48px ${density.pagePad} 56px;
  margin: 0 auto;
`;

const PageHeader = styled.header`
  display: flex;
  gap: 20px;
  align-items: flex-end;
  justify-content: space-between;
  margin-bottom: 24px;

  p {
    margin-top: 4px;
    color: ${color.textMuted};
  }
`;

const Row = styled.div<{ $wrap?: boolean; $gap?: number }>`
  display: flex;
  flex-wrap: ${({ $wrap }) => ($wrap === false ? 'nowrap' : 'wrap')};
  gap: ${({ $gap }) => $gap ?? 8}px;
  align-items: center;
`;

const Stack = styled.div<{ $gap?: number }>`
  display: flex;
  flex-direction: column;
  gap: ${({ $gap }) => $gap ?? 20}px;
  min-width: 0;
`;

const Grid = styled.div<{ $columns?: number; $min?: string }>`
  display: grid;
  grid-template-columns: ${({ $columns, $min }) =>
    $columns ? `repeat(${$columns}, minmax(0, 1fr))` : `repeat(auto-fit, minmax(${$min ?? '320px'}, 1fr))`};
  gap: ${density.gap};
`;

const Card = styled.section`
  min-width: 0;
  padding: 20px 22px;
  background: ${color.surface};
  border: 1px solid ${color.border};
  border-radius: ${radius.lg};
  box-shadow: ${shadow.sm};
`;

const CardHead = styled.div`
  display: flex;
  gap: 12px;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 14px;
`;

const Divider = styled.hr`
  width: 100%;
  margin: 0;
  border: 0;
  border-top: 1px solid ${color.border};
`;

export { Card, CardHead, Divider, Grid, Page, PageHeader, Row, Stack };
