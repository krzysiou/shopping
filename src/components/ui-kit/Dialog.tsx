import type { ReactNode } from 'react';

import { Backdrop, DialogHead, Panel } from '@/components/ui-kit/Dialog.styles';
import { useModal } from '@/hooks/UseModal';

type Props = {
  title: string;
  subtitle?: string;
  onClose: () => void;
  children: ReactNode;
};

/**
 * Centered modal. Clicking the backdrop or pressing Escape closes it.
 */
const Dialog = ({ title, subtitle, onClose, children }: Props) => {
  const panel = useModal<HTMLDivElement>(onClose);

  return (
    <Backdrop onMouseDown={event => event.target === event.currentTarget && onClose()}>
      <Panel ref={panel} role="dialog" aria-modal="true" aria-label={title}>
        <DialogHead>
          <h2>{title}</h2>
          {subtitle ? <p>{subtitle}</p> : null}
        </DialogHead>
        {children}
      </Panel>
    </Backdrop>
  );
};

export { Dialog };
