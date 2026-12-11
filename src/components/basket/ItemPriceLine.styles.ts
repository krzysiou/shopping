import styled from 'styled-components';

import { color, radius } from '@/app/theme/theme';

const PriceLine = styled.small<{ $ended?: boolean }>`
  font-size: 12px;
  font-weight: 600;
  font-variant-numeric: tabular-nums;
  color: ${({ $ended }) => ($ended ? color.textFaint : color.promoText)};
`;

const OneDay = styled.span`
  display: inline-block;
  padding: 0 6px;
  margin-left: 6px;
  color: ${color.warning};
  background: ${color.warningSoft};
  border-radius: ${radius.sm};
`;

export { OneDay, PriceLine };
