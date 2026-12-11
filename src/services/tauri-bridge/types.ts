import type { LanguagePreference } from '@/i18n/locale';

type ThemePreference = 'system' | 'light' | 'dark';
type Density = 'comfortable' | 'compact';

type Settings = {
  theme: ThemePreference;
  language: LanguagePreference;
  sidebarHidden: boolean;
  /** The list shown beside the products is closed. */
  basketHidden: boolean;
  palette: string;
  font: string;
  density: Density;
};

type AppInfo = {
  version: string;
  dataDir: string;
  lastRefreshed: string | null;
};

type RefreshProgress = {
  running: boolean;
  stage: '' | 'leaflets' | 'pages';
  done: number;
  total: number;
  error: string | null;
  revision: number;
};

type Leaflet = {
  uuid: string;
  title: string;
  validFrom: string | null;
  validTo: string | null;
  upcoming: boolean;
  expired: boolean;
  coverUrl: string;
  pageCount: number;
  offerCount: number;
};

/** A product on offer, read from a leaflet page. */
type Offer = {
  id: number;
  leafletUuid: string;
  leafletTitle: string;
  page: number;
  /** File name of the picture cut from the page. */
  picture: string;
  /** Where on the page the offer is: left, top, width, height as fractions. */
  area: [number, number, number, number];
  title: string;
  category: string;
  priceCents: number | null;
  regularCents: number | null;
  label: string;
  unitPrice: string;
  card: boolean;
  /** The price agrees with another number printed next to it. */
  verified: boolean;
  validFrom: string | null;
  validTo: string | null;
  upcoming: boolean;
};

type OfferFilter = {
  search: string;
  leafletUuid: string;
  category: string;
  limit: number;
};

type OfferPage = {
  items: Offer[];
  total: number;
  /** Offers per category, ignoring the category filter. */
  categories: { key: string; count: number }[];
};

type LeafletPage = {
  page: number;
  imageUrl: string;
  validFrom: string | null;
  validTo: string | null;
  offers: Offer[];
};

type ListSummary = {
  id: number;
  name: string;
  updatedAt: string;
  itemCount: number;
  checkedCount: number;
  promoCount: number;
};

/** The offer shown with a list item. */
type ItemOffer = {
  label: string;
  priceCents: number | null;
  regularCents: number | null;
  card: boolean;
  validFrom: string | null;
  validTo: string | null;
  upcoming: boolean;
  expired: boolean;
  leafletUuid: string | null;
  page: number | null;
};

type ListItem = {
  id: number;
  name: string;
  category: string;
  picture: string;
  quantity: number;
  note: string;
  checked: boolean;
  /** Null for items typed in by hand. */
  offer: ItemOffer | null;
};

type ShoppingList = {
  id: number;
  name: string;
  updatedAt: string;
  items: ListItem[];
};

type ItemPatch = {
  quantity?: number;
  note?: string;
  checked?: boolean;
};

export type {
  AppInfo,
  Density,
  ItemOffer,
  ItemPatch,
  Leaflet,
  LeafletPage,
  ListItem,
  ListSummary,
  Offer,
  OfferFilter,
  OfferPage,
  RefreshProgress,
  Settings,
  ShoppingList,
  ThemePreference,
};
