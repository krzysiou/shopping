import { describe, expect, it } from 'vitest';

import type { ListItem } from '../../../src/services/tauri-bridge/types';

import { groupItems, itemOfOffer } from '../../../src/utils/shopping';

const item = (patch: Partial<ListItem>): ListItem => ({
  id: 1,
  name: 'Item',
  category: 'other',
  picture: '',
  quantity: 1,
  note: '',
  checked: false,
  offer: null,
  ...patch,
});

describe('groupItems', () => {
  it('groups open items in the order of the shop and keeps ticked ones apart', () => {
    const { groups, done } = groupItems([
      item({ id: 1, category: 'drinks' }),
      item({ id: 2, category: 'dairy' }),
      item({ id: 3, category: 'drinks' }),
      item({ id: 4, checked: true }),
      item({ id: 5, category: 'Nabiał' }),
    ]);

    expect(groups.map(group => group.items.map(entry => entry.id))).toEqual([[2], [1, 3], [5]]);
    expect(done.map(entry => entry.id)).toEqual([4]);
  });
});

describe('itemOfOffer', () => {
  it('finds a leaflet offer on a list by its title', () => {
    const items = [item({ name: 'Passata Gusto Bello', quantity: 3 })];

    expect(itemOfOffer(items, 'Passata  Gusto Bello')?.quantity).toBe(3);
    expect(itemOfOffer(items, 'Passata')).toBeUndefined();
  });
});
