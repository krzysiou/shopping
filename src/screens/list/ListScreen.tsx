import { useEffect, useRef, useState } from 'react';
import { Copy, ShoppingBasket, Tag, Trash2 } from 'lucide-react';

import { useBasket } from '@/app/state/Basket';
import { useNavigation } from '@/app/state/Navigation';
import { useRefresh } from '@/app/state/Refresh';
import { ShareActions } from '@/components/share/ShareActions';
import { Button, IconButton } from '@/components/ui-kit/Button.styles';
import { ConfirmDialog } from '@/components/ui-kit/ConfirmDialog';
import { EmptyState, ErrorBanner } from '@/components/ui-kit/Feedback';
import { useResource } from '@/hooks/UseResource';
import { useI18n } from '@/i18n/I18n';
import { AddItem } from '@/screens/list/AddItem';
import { ItemRow } from '@/screens/list/ItemRow';
import {
  Actions,
  AddRow,
  Card,
  GroupTitle,
  Header,
  ListPage,
  Meta,
  NameInput,
  Progress,
} from '@/screens/list/ListScreen.styles';
import { api } from '@/services/tauri-bridge/commands';
import { categoryLabel } from '@/utils/categories';
import { relativeTime } from '@/utils/dates';
import { groupItems } from '@/utils/shopping';

type Props = {
  id: number;
  /** The list was just made: its name is ready to be typed over. */
  naming: boolean;
};

/**
 * One shopping list: add, tick off, share, copy for the next trip or delete.
 */
const ListScreen = ({ id, naming }: Props) => {
  const { t, tn } = useI18n();
  const { navigate } = useNavigation();
  const { progress } = useRefresh();
  const { change, setTarget, removeItems, changes } = useBasket();
  const list = useResource(`list:${id}:${progress.revision}`, () => api.getList(id));
  const [name, setName] = useState('');
  const [deleting, setDeleting] = useState(false);
  const input = useRef<HTMLInputElement>(null);

  const loaded = list.data?.id === id ? list.data : undefined;
  const loadedName = loaded?.name;
  useEffect(() => setName(loadedName ?? ''), [loadedName]);
  useEffect(() => setTarget(id), [id, setTarget]);

  const ready = loadedName !== undefined;
  useEffect(() => {
    if (naming && ready) {
      input.current?.select();
    }
  }, [naming, ready]);

  const { reload } = list;
  useEffect(() => {
    if (changes > 0) {
      reload();
    }
  }, [changes, reload]);

  const rename = () => {
    const next = name.trim();
    if (next !== '' && next !== loadedName) {
      change(() => api.renameList(id, next));
    } else {
      setName(loadedName ?? '');
    }
  };

  const items = loaded?.items ?? [];
  const { groups, done } = groupItems(items);
  const open = items.length - done.length;
  const onSale = items.filter(item => item.offer && !item.offer.expired).length;

  return (
    <ListPage>
      <Header>
        <NameInput
          ref={input}
          value={name}
          maxLength={120}
          aria-label={t('lists.name')}
          onChange={event => setName(event.target.value)}
          onBlur={rename}
          onKeyDown={event => event.key === 'Enter' && event.currentTarget.blur()}
        />
        <Actions>
          <IconButton
            title={t('lists.duplicate')}
            aria-label={t('lists.duplicate')}
            onClick={() =>
              change(async () => {
                const copy = await api.duplicateList(id, t('lists.copyName', { name: loadedName ?? '' }));
                navigate({ name: 'list', id: copy, naming: true });
              })
            }
          >
            <Copy size={17} />
          </IconButton>
          <IconButton title={t('lists.delete')} aria-label={t('lists.delete')} onClick={() => setDeleting(true)}>
            <Trash2 size={17} />
          </IconButton>
          <ShareActions listId={id} listName={loadedName ?? ''} disabled={items.length === 0} />
        </Actions>
      </Header>

      {loaded ? (
        <Meta>
          <span>{tn('list.toBuy', open)}</span>
          {onSale > 0 ? <span>{t('lists.onSale', { count: onSale })}</span> : null}
          <span>{t('lists.updated', { time: relativeTime(loaded.updatedAt) })}</span>
        </Meta>
      ) : null}
      <Progress
        $value={items.length === 0 ? 0 : done.length / items.length}
        role="progressbar"
        aria-label={t('list.progress')}
        aria-valuenow={done.length}
        aria-valuemin={0}
        aria-valuemax={items.length}
      />

      {list.error ? <ErrorBanner>{list.error}</ErrorBanner> : null}

      <AddRow>
        <AddItem listId={id} />
        <Button onClick={() => navigate({ name: 'products' })}>
          <Tag size={15} /> {t('list.browse')}
        </Button>
      </AddRow>

      <Card>
        {loaded && items.length === 0 ? (
          <EmptyState icon={<ShoppingBasket size={28} />} title={t('editor.emptyTitle')}>
            {t('editor.emptyText')}
          </EmptyState>
        ) : null}
        {groups.map(group => (
          <section key={group.category}>
            <GroupTitle>{t(categoryLabel(group.key))}</GroupTitle>
            {group.items.map(item => (
              <ItemRow key={item.id} item={item} listId={id} />
            ))}
          </section>
        ))}
        {done.length > 0 ? (
          <section>
            <GroupTitle>
              {t('editor.done')}
              <Button $size="sm" $variant="ghost" onClick={() => removeItems(id, done)}>
                {t('editor.clearDone')}
              </Button>
            </GroupTitle>
            {done.map(item => (
              <ItemRow key={item.id} item={item} listId={id} />
            ))}
          </section>
        ) : null}
      </Card>

      {deleting ? (
        <ConfirmDialog
          title={t('lists.deleteTitle', { name: loadedName ?? '' })}
          message={t('lists.deleteText')}
          confirmLabel={t('common.delete')}
          onClose={() => setDeleting(false)}
          onConfirm={() => {
            setDeleting(false);
            change(async () => {
              await api.deleteList(id);
              navigate({ name: 'products' });
            });
          }}
        />
      ) : null}
    </ListPage>
  );
};

export { ListScreen };
