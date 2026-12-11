import styled from 'styled-components';

import { color, radius, spin } from '@/app/theme/theme';

const SpinnerIcon = styled.span<{ $size: number }>`
  display: inline-flex;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  width: ${({ $size }) => $size}px;
  height: ${({ $size }) => $size}px;
  line-height: 0;
  vertical-align: -2px;

  svg {
    display: block;
    transform-origin: 50% 50%;
    animation: ${spin} 0.9s linear infinite;
  }
`;

const Banner = styled.div<{ $tone?: 'info' | 'error' | 'success' | 'warning' }>`
  display: flex;
  gap: 12px;
  align-items: center;
  padding: 12px 16px;
  color: ${({ $tone }) =>
    $tone === 'error'
      ? color.danger
      : $tone === 'success'
        ? color.success
        : $tone === 'warning'
          ? color.warning
          : color.textMuted};
  background: ${({ $tone }) =>
    $tone === 'error'
      ? color.dangerSoft
      : $tone === 'success'
        ? color.successSoft
        : $tone === 'warning'
          ? color.warningSoft
          : color.surface2};
  border: 1px solid ${({ $tone }) => ($tone && $tone !== 'info' ? 'transparent' : color.border)};
  border-radius: ${radius.md};

  > svg {
    flex-shrink: 0;
  }
`;

const BannerBody = styled.div`
  flex: 1;
  min-width: 0;
  overflow-wrap: anywhere;
`;

const Empty = styled.div`
  display: flex;
  flex-direction: column;
  gap: 10px;
  align-items: center;
  max-width: 460px;
  padding: 56px 24px;
  margin: 0 auto;
  text-align: center;

  p {
    margin-bottom: 8px;
    color: ${color.textMuted};
  }
`;

const EmptyIcon = styled.div`
  display: flex;
  align-items: center;
  justify-content: center;
  width: 60px;
  height: 60px;
  margin-bottom: 6px;
  color: ${color.accentText};
  background: ${color.accentSoft};
  border-radius: 18px;
`;

export { Banner, BannerBody, Empty, EmptyIcon, SpinnerIcon };
