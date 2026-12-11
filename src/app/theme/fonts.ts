type FontChoice = {
  id: string;
  name: string;
  stack: string;
};

const SYSTEM = 'system-ui, -apple-system, "Segoe UI", sans-serif';

const FONTS: FontChoice[] = [
  { id: 'inter', name: 'Inter', stack: `"Inter Variable", ${SYSTEM}` },
  { id: 'system', name: 'System', stack: SYSTEM },
  { id: 'rounded', name: 'Rounded', stack: `ui-rounded, "SF Pro Rounded", ${SYSTEM}` },
  { id: 'serif', name: 'Serif', stack: 'ui-serif, "New York", Georgia, serif' },
  { id: 'mono', name: 'Mono', stack: 'ui-monospace, "SF Mono", menlo, monospace' },
];

const DEFAULT_FONT = 'inter';

/**
 * The font with this id, or the default one for an unknown id.
 */
const findFont = (id: string): FontChoice => FONTS.find(font => font.id === id) ?? (FONTS[0] as FontChoice);

export type { FontChoice };
export { DEFAULT_FONT, FONTS, findFont };
