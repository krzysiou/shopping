import type { ReactNode } from 'react';

import { AlertTriangle, CheckCircle2, Info, Loader2 } from 'lucide-react';

import { Banner, BannerBody, Empty, EmptyIcon, SpinnerIcon } from '@/components/ui-kit/Feedback.styles';

/**
 * Spinning loader icon.
 */
const Spinner = ({ size = 16 }: { size?: number }) => (
  <SpinnerIcon $size={size}>
    <Loader2 size={size} />
  </SpinnerIcon>
);

type BannerProps = {
  children: ReactNode;
  action?: ReactNode;
};

/**
 * Neutral information banner.
 */
const InfoBanner = ({ children, action }: BannerProps) => (
  <Banner $tone="info">
    <Info size={18} />
    <BannerBody>{children}</BannerBody>
    {action}
  </Banner>
);

/**
 * Error banner with an optional action on the right.
 */
const ErrorBanner = ({ children, action }: BannerProps) => (
  <Banner $tone="error">
    <AlertTriangle size={18} />
    <BannerBody>{children}</BannerBody>
    {action}
  </Banner>
);

/**
 * Success banner with an optional action on the right.
 */
const SuccessBanner = ({ children, action }: BannerProps) => (
  <Banner $tone="success">
    <CheckCircle2 size={18} />
    <BannerBody>{children}</BannerBody>
    {action}
  </Banner>
);

/**
 * Warning banner with an optional action on the right.
 */
const WarningBanner = ({ children, action }: BannerProps) => (
  <Banner $tone="warning">
    <AlertTriangle size={18} />
    <BannerBody>{children}</BannerBody>
    {action}
  </Banner>
);

/**
 * Centered message for empty lists and screens.
 */
const EmptyState = ({
  icon,
  title,
  children,
  action,
}: {
  icon: ReactNode;
  title: string;
  children?: ReactNode;
  action?: ReactNode;
}) => (
  <Empty>
    <EmptyIcon>{icon}</EmptyIcon>
    <h3>{title}</h3>
    {children ? <p>{children}</p> : null}
    {action}
  </Empty>
);

export { EmptyState, ErrorBanner, InfoBanner, Spinner, SuccessBanner, WarningBanner };
