import { Button } from '@/components/ui-kit/Button.styles';
import { Dialog } from '@/components/ui-kit/Dialog';
import { DialogActions } from '@/components/ui-kit/Dialog.styles';
import { useI18n } from '@/i18n/I18n';

type Props = {
  title: string;
  message: string;
  confirmLabel: string;
  onConfirm: () => void;
  onClose: () => void;
};

/**
 * Asks before something destructive. Cancel has the focus, so Enter is safe.
 */
const ConfirmDialog = ({ title, message, confirmLabel, onConfirm, onClose }: Props) => {
  const { t } = useI18n();
  return (
    <Dialog title={title} subtitle={message} onClose={onClose}>
      <DialogActions>
        <Button autoFocus $variant="ghost" onClick={onClose}>
          {t('common.cancel')}
        </Button>
        <Button $variant="danger" $armed onClick={onConfirm}>
          {confirmLabel}
        </Button>
      </DialogActions>
    </Dialog>
  );
};

export { ConfirmDialog };
