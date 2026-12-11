import { createGlobalStyle } from 'styled-components';

import type { Palette } from '@/app/theme/palettes';

import { accentDeclarations } from '@/app/theme/palettes';
import { color, ease, font } from '@/app/theme/theme';

type GlobalStylesProps = {
  $palette: Palette;
  $fontStack: string;
};

const GlobalStyles = createGlobalStyle<GlobalStylesProps>`
  :root {
    color-scheme: light;

    ${({ $palette }) => accentDeclarations($palette.light)}
    --bg: #f5f7f6;
    --bg-sidebar: #ecf0ee;
    --surface: #fff;
    --surface-2: #f8faf9;
    --surface-hover: #eef2f0;
    --sidebar-hover: rgb(19 28 24 / 7%);
    --border: #e3e9e6;
    --border-strong: #cfd8d3;
    --text: #131c18;
    --text-muted: #56655d;
    --text-faint: #8a988f;
    --success: #0b7a43;
    --success-soft: #e0f3e9;
    --warning: #9a5b00;
    --warning-soft: #fcefd3;
    --danger: #c0343a;
    --danger-soft: #fbe6e6;
    --promo: #e0242c;
    --promo-soft: #fdeaea;
    --promo-text: #b3151d;
    --on-promo: #fff;
    --sticker: #ffd43b;
    --on-sticker: #3b2a00;
    --overlay: rgb(245 247 246 / 78%);
    --shadow-sm: 0 1px 2px rgb(16 24 20 / 6%);
    --shadow-md: 0 8px 24px rgb(16 24 20 / 8%), 0 2px 6px rgb(16 24 20 / 5%);
    --shadow-lg: 0 24px 60px rgb(16 24 20 / 18%);
    --font-sans: ${({ $fontStack }) => $fontStack};
    --font-mono: ui-monospace, "SF Mono", menlo, monospace;
    --row-y: 12px;
    --gap: 20px;
    --page-pad: 40px;
  }

  [data-theme="dark"] {
    color-scheme: dark;

    ${({ $palette }) => accentDeclarations($palette.dark)}
    --bg: #121212;
    --bg-sidebar: #0d0d0d;
    --surface: #1a1a1a;
    --surface-2: #1f1f1f;
    --surface-hover: #292929;
    --sidebar-hover: rgb(255 255 255 / 7%);
    --border: #2a2a2a;
    --border-strong: #3b3b3b;
    --text: #ececec;
    --text-muted: #a3a3a3;
    --text-faint: #6e6e6e;
    --success: #4cc28a;
    --success-soft: rgb(76 194 138 / 13%);
    --warning: #e8b04a;
    --warning-soft: rgb(232 176 74 / 13%);
    --danger: #f07171;
    --danger-soft: rgb(240 113 113 / 13%);
    --promo: #ff6b6b;
    --promo-soft: rgb(255 107 107 / 14%);
    --promo-text: #ff9b9b;
    --on-promo: #2b0508;
    --sticker: #ffd43b;
    --on-sticker: #3b2a00;
    --overlay: rgb(0 0 0 / 72%);
    --shadow-sm: 0 1px 2px rgb(0 0 0 / 40%);
    --shadow-md: 0 8px 24px rgb(0 0 0 / 35%), 0 2px 6px rgb(0 0 0 / 30%);
    --shadow-lg: 0 24px 60px rgb(0 0 0 / 55%);
  }

  [data-density="compact"] {
    --row-y: 6px;
    --gap: 14px;
    --page-pad: 28px;
  }

  *,
  *::before,
  *::after {
    box-sizing: border-box;
  }

  html,
  body,
  #root {
    height: 100%;
    margin: 0;
  }

  body {
    overflow: hidden;
    font-family: ${font.sans};
    font-size: 14px;
    line-height: 1.5;
    color: ${color.text};
    cursor: default;
    user-select: none;
    background: ${color.bg};
    -webkit-font-smoothing: antialiased;
    transition: background-color 0.2s ${ease}, color 0.2s ${ease};
  }

  h1,
  h2,
  h3 {
    margin: 0;
    font-weight: 650;
    letter-spacing: -0.015em;
  }

  h1 {
    font-size: 26px;
    line-height: 1.2;
  }

  h2 {
    font-size: 15px;
  }

  h3 {
    font-size: 14px;
  }

  p {
    margin: 0;
  }

  button,
  input,
  select,
  textarea {
    font: inherit;
    color: inherit;
  }

  button {
    cursor: pointer;
  }

  button:disabled {
    cursor: not-allowed;
  }

  input,
  textarea {
    user-select: text;
  }

  :focus-visible {
    outline: 2px solid ${color.accent};
    outline-offset: 2px;
  }

  ::selection {
    background: ${color.accentSoft};
  }

  ::-webkit-scrollbar {
    width: 10px;
    height: 10px;
  }

  ::-webkit-scrollbar-thumb {
    background: ${color.borderStrong};
    background-clip: content-box;
    border: 3px solid transparent;
    border-radius: 10px;
  }

  ::-webkit-scrollbar-track {
    background: transparent;
  }

  @media (prefers-reduced-motion: reduce) {
    *,
    *::before,
    *::after {
      transition-duration: 0.01ms !important;
      animation-duration: 0.01ms !important;
    }
  }
`;

export type { GlobalStylesProps };
export { GlobalStyles };
