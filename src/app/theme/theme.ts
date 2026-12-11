import { keyframes } from 'styled-components';

const color = {
  bg: 'var(--bg)',
  bgSidebar: 'var(--bg-sidebar)',
  surface: 'var(--surface)',
  surface2: 'var(--surface-2)',
  surfaceHover: 'var(--surface-hover)',
  sidebarHover: 'var(--sidebar-hover)',
  border: 'var(--border)',
  borderStrong: 'var(--border-strong)',
  text: 'var(--text)',
  textMuted: 'var(--text-muted)',
  textFaint: 'var(--text-faint)',
  accent: 'var(--accent)',
  accentHover: 'var(--accent-hover)',
  accentSoft: 'var(--accent-soft)',
  accentText: 'var(--accent-text)',
  onAccent: 'var(--on-accent)',
  success: 'var(--success)',
  successSoft: 'var(--success-soft)',
  warning: 'var(--warning)',
  warningSoft: 'var(--warning-soft)',
  danger: 'var(--danger)',
  dangerSoft: 'var(--danger-soft)',
  overlay: 'var(--overlay)',
  promo: 'var(--promo)',
  promoSoft: 'var(--promo-soft)',
  promoText: 'var(--promo-text)',
  onPromo: 'var(--on-promo)',
  sticker: 'var(--sticker)',
  onSticker: 'var(--on-sticker)',
};

const shadow = {
  sm: 'var(--shadow-sm)',
  md: 'var(--shadow-md)',
  lg: 'var(--shadow-lg)',
};

const radius = {
  sm: '8px',
  md: '12px',
  lg: '16px',
  pill: '999px',
};

const font = {
  sans: 'var(--font-sans)',
  mono: 'var(--font-mono)',
};

const density = {
  rowY: 'var(--row-y)',
  gap: 'var(--gap)',
  pagePad: 'var(--page-pad)',
};

const ease = 'cubic-bezier(0.2, 0.7, 0.2, 1)';

const sidebarWidth = '236px';

const spin = keyframes`
  to {
    transform: rotate(360deg);
  }
`;

const rise = keyframes`
  from {
    opacity: 0;
    transform: translateY(4px);
  }

  to {
    opacity: 1;
    transform: none;
  }
`;

type Tone = 'default' | 'muted' | 'faint' | 'accent' | 'success' | 'warning' | 'danger';

const toneColor: Record<Tone, string> = {
  default: color.text,
  muted: color.textMuted,
  faint: color.textFaint,
  accent: color.accentText,
  success: color.success,
  warning: color.warning,
  danger: color.danger,
};

export type { Tone };
export { color, density, ease, font, radius, rise, shadow, sidebarWidth, spin, toneColor };
