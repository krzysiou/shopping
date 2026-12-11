import type { ListItem } from '@/services/tauri-bridge/types';

import { categoryPosition } from './categories';

type Group = { category: number; key: string; items: ListItem[] };

/**
 * Items still to buy, grouped by category in the order a shop is walked, and
 * the ones already in the basket.
 */
const groupItems = (items: ListItem[]): { groups: Group[]; done: ListItem[] } => {
  const groups: Group[] = [];
  for (const item of items.filter(entry => !entry.checked)) {
    const category = categoryPosition(item.category);
    const group = groups.find(entry => entry.category === category);
    if (group) {
      group.items.push(item);
    } else {
      groups.push({ category, key: item.category, items: [item] });
    }
  }
  groups.sort((a, b) => a.category - b.category);
  return { groups, done: items.filter(entry => entry.checked) };
};

/**
 * The item holding a leaflet offer. Offers are kept by their title, with spaces
 * tidied the way the list stores them.
 */
const itemOfOffer = (items: ListItem[], title: string): ListItem | undefined => {
  const name = title.split(/\s+/).filter(Boolean).join(' ').slice(0, 300);
  return items.find(item => item.name === name);
};

export type { Group };
export { groupItems, itemOfOffer };
