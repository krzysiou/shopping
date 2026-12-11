import { invoke } from '@tauri-apps/api/core';

import type {
  AppInfo,
  ItemPatch,
  Leaflet,
  LeafletPage,
  ListItem,
  ListSummary,
  OfferFilter,
  OfferPage,
  RefreshProgress,
  Settings,
  ShoppingList,
} from '@/services/tauri-bridge/types';

import { getLanguage } from '@/i18n/locale';
import { translate } from '@/i18n/translate';

/**
 * Typed wrappers around the Rust commands in `src-tauri/src/commands/`.
 */
const api = {
  appInfo: () => invoke<AppInfo>('app_info'),
  getSettings: () => invoke<Settings>('get_settings'),
  saveSettings: (settings: Settings) => invoke<Settings>('save_settings', { settings }),
  revealDataDir: () => invoke<void>('reveal_data_dir'),

  startRefresh: (force: boolean) => invoke<void>('start_refresh', { force }),
  refreshStatus: () => invoke<RefreshProgress>('refresh_status'),
  listLeaflets: () => invoke<Leaflet[]>('list_leaflets'),
  listOffers: (filter: OfferFilter) => invoke<OfferPage>('list_offers', { filter }),
  leafletPages: (uuid: string) => invoke<LeafletPage[]>('leaflet_pages', { uuid }),
  openLeaflet: (uuid: string) => invoke<void>('open_leaflet', { uuid }),

  listLists: () => invoke<ListSummary[]>('list_lists'),
  getList: (id: number) => invoke<ShoppingList>('get_list', { id }),
  createList: (name: string) => invoke<number>('create_list', { name }),
  renameList: (id: number, name: string) => invoke<void>('rename_list', { id, name }),
  duplicateList: (id: number, name: string) => invoke<number>('duplicate_list', { id, name }),
  deleteList: (id: number) => invoke<void>('delete_list', { id }),
  addOffer: (listId: number, offerId: number, quantity: number) =>
    invoke<void>('add_offer', { listId, offerId, quantity }),
  addCustomItem: (listId: number, name: string) => invoke<void>('add_custom_item', { listId, name }),
  restoreItem: (listId: number, item: ListItem) => invoke<void>('restore_item', { listId, item }),
  updateItem: (id: number, patch: ItemPatch) => invoke<void>('update_item', { id, patch }),
  deleteItem: (id: number) => invoke<void>('delete_item', { id }),
  clearChecked: (listId: number) => invoke<void>('clear_checked', { listId }),
  listText: (id: number, language: string) => invoke<string>('list_text', { id, language }),
  saveList: (id: number, language: string, destination: string) =>
    invoke<void>('save_list', { id, language, destination }),
  airdropList: (id: number, language: string) => invoke<void>('airdrop_list', { id, language }),
};

/**
 * Turns anything thrown by `invoke` into a readable message.
 */
const errorMessage = (error: unknown): string => {
  if (typeof error === 'string') {
    return error;
  }
  if (error instanceof Error) {
    return error.message;
  }
  return translate(getLanguage(), 'common.error');
};

export { api, errorMessage };
