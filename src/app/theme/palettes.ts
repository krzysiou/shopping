type AccentColors = {
  accent: string;
  accentHover: string;
  accentSoft: string;
  accentText: string;
  onAccent: string;
};

type Palette = {
  id: string;
  name: string;
  swatch: string;
  light: AccentColors;
  dark: AccentColors;
};

const PALETTES: Palette[] = [
  {
    id: 'emerald',
    name: 'Emerald',
    swatch: '#10b981',
    light: {
      accent: '#047857',
      accentHover: '#065f46',
      accentSoft: 'rgb(4 120 87 / 10%)',
      accentText: '#047857',
      onAccent: '#fff',
    },
    dark: {
      accent: '#34d399',
      accentHover: '#6ee7b7',
      accentSoft: 'rgb(52 211 153 / 14%)',
      accentText: '#6ee7b7',
      onAccent: '#04281c',
    },
  },
  {
    id: 'teal',
    name: 'Teal',
    swatch: '#14b8a6',
    light: {
      accent: '#0f766e',
      accentHover: '#115e59',
      accentSoft: 'rgb(15 118 110 / 10%)',
      accentText: '#0f766e',
      onAccent: '#fff',
    },
    dark: {
      accent: '#2dd4bf',
      accentHover: '#5eead4',
      accentSoft: 'rgb(45 212 191 / 14%)',
      accentText: '#5eead4',
      onAccent: '#032b27',
    },
  },
  {
    id: 'blue',
    name: 'Blue',
    swatch: '#3b82f6',
    light: {
      accent: '#2563eb',
      accentHover: '#1d4ed8',
      accentSoft: 'rgb(37 99 235 / 10%)',
      accentText: '#1d4ed8',
      onAccent: '#fff',
    },
    dark: {
      accent: '#60a5fa',
      accentHover: '#93c5fd',
      accentSoft: 'rgb(96 165 250 / 14%)',
      accentText: '#93c5fd',
      onAccent: '#071b36',
    },
  },
  {
    id: 'violet',
    name: 'Violet',
    swatch: '#8b5cf6',
    light: {
      accent: '#6d28d9',
      accentHover: '#5b21b6',
      accentSoft: 'rgb(109 40 217 / 9%)',
      accentText: '#6d28d9',
      onAccent: '#fff',
    },
    dark: {
      accent: '#a78bfa',
      accentHover: '#c4b5fd',
      accentSoft: 'rgb(167 139 250 / 15%)',
      accentText: '#c4b5fd',
      onAccent: '#1a0b3a',
    },
  },
  {
    id: 'rose',
    name: 'Rose',
    swatch: '#f43f5e',
    light: {
      accent: '#be123c',
      accentHover: '#9f1239',
      accentSoft: 'rgb(190 18 60 / 9%)',
      accentText: '#be123c',
      onAccent: '#fff',
    },
    dark: {
      accent: '#fb7185',
      accentHover: '#fda4af',
      accentSoft: 'rgb(251 113 133 / 14%)',
      accentText: '#fda4af',
      onAccent: '#3a0614',
    },
  },
  {
    id: 'amber',
    name: 'Amber',
    swatch: '#f59e0b',
    light: {
      accent: '#b45309',
      accentHover: '#92400e',
      accentSoft: 'rgb(180 83 9 / 10%)',
      accentText: '#92400e',
      onAccent: '#fff',
    },
    dark: {
      accent: '#fbbf24',
      accentHover: '#fcd34d',
      accentSoft: 'rgb(251 191 36 / 14%)',
      accentText: '#fcd34d',
      onAccent: '#2e1c02',
    },
  },
  {
    id: 'ladybird',
    name: 'Ladybird',
    swatch: '#e30613',
    light: {
      accent: '#c4101a',
      accentHover: '#9e0b13',
      accentSoft: 'rgb(196 16 26 / 9%)',
      accentText: '#ab0e17',
      onAccent: '#fff',
    },
    dark: {
      accent: '#ff7a70',
      accentHover: '#ffa39b',
      accentSoft: 'rgb(255 122 112 / 15%)',
      accentText: '#ffa39b',
      onAccent: '#350604',
    },
  },
  {
    id: 'graphite',
    name: 'Graphite',
    swatch: '#64748b',
    light: {
      accent: '#334155',
      accentHover: '#1e293b',
      accentSoft: 'rgb(51 65 85 / 10%)',
      accentText: '#334155',
      onAccent: '#fff',
    },
    dark: {
      accent: '#cbd5e1',
      accentHover: '#e2e8f0',
      accentSoft: 'rgb(203 213 225 / 14%)',
      accentText: '#e2e8f0',
      onAccent: '#0f172a',
    },
  },
];

const DEFAULT_PALETTE = 'emerald';

/**
 * The palette with this id, or the default one for an unknown id.
 */
const findPalette = (id: string): Palette => PALETTES.find(palette => palette.id === id) ?? (PALETTES[0] as Palette);

/**
 * CSS custom property declarations for one palette in one mode.
 */
const accentDeclarations = (colors: AccentColors): string => `
    --accent: ${colors.accent};
    --accent-hover: ${colors.accentHover};
    --accent-soft: ${colors.accentSoft};
    --accent-text: ${colors.accentText};
    --on-accent: ${colors.onAccent};`;

export type { AccentColors, Palette };
export { accentDeclarations, DEFAULT_PALETTE, findPalette, PALETTES };
