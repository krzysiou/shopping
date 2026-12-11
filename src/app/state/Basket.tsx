import type { ReactNode } from 'react';

import { createContext, useCallback, useContext, useEffect, useMemo, useRef, useState } from 'react';

import type { ItemPatch, ListItem, ListSummary, Offer, ShoppingList } from '@/services/tauri-bridge/types';

import { useRefresh } from '@/app/state/Refresh';
import { Toast, ToastAction } from '@/components/ui-kit/Toast.styles';
import { useI18n } from '@/i18n/I18n';
import { api, errorMessage } from '@/services/tauri-bridge/commands';

type Notice = {
  message: string;
  failed?: boolean;
  /** One thing that can be done about it, such as undoing it. */
  action?: { label: string; run: () => void };
};

type BasketValue = {
  lists: ListSummary[];
  /** The lists have been read at least once. */
  ready: boolean;
  /** The list that "add" buttons outside a list put things on. */
  target: number | null;
  setTarget: (id: number) => void;
  /** What is on that list now. */
  targetList: ShoppingList | null;
  addOffer: (offer: Offer, listId?: number, quantity?: number) => Promise<void>;
  addCustom: (name: string, listId?: number) => Promise<void>;
  updateItem: (item: ListItem, patch: ItemPatch) => Promise<void>;
  /** Removes items, offering to put them back. */
  removeItems: (listId: number, items: ListItem[]) => Promise<void>;
  /** Runs a change to the lists and reloads everything showing them. */
  change: (action: () => Promise<unknown>) => Promise<void>;
  notify: (notice: Notice) => void;
  /** Counts up after every change made through this context. */
  changes: number;
};

const TOAST_MS = 2600;
const TOAST_WITH_ACTION_MS = 6000;

const BasketContext = createContext<BasketValue | null>(null);

/**
 * The shopping lists, the one new things go to, and short confirmations.
 */
const BasketProvider = ({ children }: { children: ReactNode }) => {
  const { t } = useI18n();
  const { progress } = useRefresh();
  const [lists, setLists] = useState<ListSummary[]>([]);
  const [ready, setReady] = useState(false);
  const [chosen, setTarget] = useState<number | null>(null);
  const [changes, setChanges] = useState(0);
  const [toast, setToast] = useState<Notice | null>(null);
  const timer = useRef<number | undefined>(undefined);

  const notify = useCallback((notice: Notice) => {
    window.clearTimeout(timer.current);
    setToast(notice);
    timer.current = window.setTimeout(() => setToast(null), notice.action ? TOAST_WITH_ACTION_MS : TOAST_MS);
  }, []);
  const fail = useCallback((caught: unknown) => notify({ message: errorMessage(caught), failed: true }), [notify]);

  // Offers shown on lists change with new leaflet data too.
  const version = `${changes}:${progress.revision}`;
  useEffect(() => {
    void version;
    api
      .listLists()
      .then(found => {
        setLists(found);
        setReady(true);
      })
      .catch(fail);
  }, [version, fail]);

  const target = lists.some(list => list.id === chosen) ? chosen : (lists[0]?.id ?? null);

  const [loaded, setLoaded] = useState<ShoppingList | null>(null);
  useEffect(() => {
    void version;
    if (target === null) {
      return;
    }
    let current = true;
    api
      .getList(target)
      .then(list => current && setLoaded(list))
      .catch(caught => current && fail(caught));
    return () => {
      current = false;
    };
  }, [target, version, fail]);
  // Never show the items of the list chosen before.
  const targetList = loaded && loaded.id === target ? loaded : null;

  const change = useCallback(
    async (action: () => Promise<unknown>) => {
      try {
        await action();
      } catch (caught) {
        fail(caught);
      } finally {
        setChanges(count => count + 1);
      }
    },
    [fail],
  );

  // Adds to `listId`, the chosen list, or a new one when there is none yet.
  const add = useCallback(
    (name: string, listId: number | undefined, put: (id: number) => Promise<void>) =>
      change(async () => {
        const id = listId ?? target ?? (await api.createList(t('lists.defaultName')));
        await put(id);
        // Adding to a named list leaves the chosen one as it is.
        if (listId === undefined) {
          setTarget(id);
        }
        notify({ message: t('basket.added', { name }) });
      }),
    [change, target, t, notify],
  );

  const addOffer = useCallback(
    (offer: Offer, listId?: number, quantity = 1) =>
      add(offer.title, listId, id => api.addOffer(id, offer.id, quantity)),
    [add],
  );
  const addCustom = useCallback(
    (name: string, listId?: number) => add(name, listId, id => api.addCustomItem(id, name)),
    [add],
  );
  const updateItem = useCallback(
    (item: ListItem, patch: ItemPatch) => change(() => api.updateItem(item.id, patch)),
    [change],
  );
  const removeItems = useCallback(
    (listId: number, items: ListItem[]) =>
      change(async () => {
        for (const item of items) {
          await api.deleteItem(item.id);
        }
        const [first] = items;
        notify({
          message:
            items.length === 1 && first
              ? t('basket.removed', { name: first.name })
              : t('basket.removedCount', { count: items.length }),
          action: {
            label: t('common.undo'),
            run: () => {
              setToast(null);
              change(async () => {
                for (const item of items) {
                  await api.restoreItem(listId, item);
                }
              });
            },
          },
        });
      }),
    [change, notify, t],
  );

  const value = useMemo(
    () => ({
      lists,
      ready,
      target,
      setTarget,
      targetList,
      addOffer,
      addCustom,
      updateItem,
      removeItems,
      change,
      notify,
      changes,
    }),
    [lists, ready, target, targetList, addOffer, addCustom, updateItem, removeItems, change, notify, changes],
  );

  return (
    <BasketContext.Provider value={value}>
      {children}
      {toast ? (
        <Toast role="status" $failed={toast.failed ?? false}>
          <span>{toast.message}</span>
          {toast.action ? <ToastAction onClick={toast.action.run}>{toast.action.label}</ToastAction> : null}
        </Toast>
      ) : null}
    </BasketContext.Provider>
  );
};

/**
 * Shopping lists and the actions that change them.
 */
const useBasket = (): BasketValue => {
  const value = useContext(BasketContext);
  if (!value) {
    throw new Error('useBasket must be used inside BasketProvider');
  }
  return value;
};

export { BasketProvider, useBasket };
