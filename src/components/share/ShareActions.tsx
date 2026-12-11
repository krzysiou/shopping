import { save } from '@tauri-apps/plugin-dialog';
import { ClipboardCopy, FileDown, Smartphone } from 'lucide-react';

import { useBasket } from '@/app/state/Basket';
import { Button, IconButton } from '@/components/ui-kit/Button.styles';
import { useI18n } from '@/i18n/I18n';
import { api, errorMessage } from '@/services/tauri-bridge/commands';

type Props = {
  listId: number;
  listName: string;
  disabled: boolean;
};

/**
 * Sends a list to a phone with AirDrop, copies it as text or saves it to a file.
 */
const ShareActions = ({ listId, listName, disabled }: Props) => {
  const { t, language } = useI18n();
  const { notify } = useBasket();

  const run = async (action: () => Promise<void>) => {
    try {
      await action();
    } catch (caught) {
      notify({ message: errorMessage(caught), failed: true });
    }
  };

  const copy = () =>
    run(async () => {
      await navigator.clipboard.writeText(await api.listText(listId, language));
      notify({ message: t('share.copied') });
    });

  const saveFile = () =>
    run(async () => {
      const destination = await save({
        defaultPath: `${listName.replace(/[/\\:]/g, ' ')}.txt`,
        filters: [{ name: 'Text', extensions: ['txt'] }],
      });
      if (destination) {
        await api.saveList(listId, language, destination);
        notify({ message: t('share.saved') });
      }
    });

  return (
    <>
      <IconButton disabled={disabled} onClick={copy} title={t('share.copy')} aria-label={t('share.copy')}>
        <ClipboardCopy size={17} />
      </IconButton>
      <IconButton disabled={disabled} onClick={saveFile} title={t('share.save')} aria-label={t('share.save')}>
        <FileDown size={17} />
      </IconButton>
      <Button $variant="primary" disabled={disabled} onClick={() => run(() => api.airdropList(listId, language))}>
        <Smartphone size={16} /> {t('share.airdrop')}
      </Button>
    </>
  );
};

export { ShareActions };
