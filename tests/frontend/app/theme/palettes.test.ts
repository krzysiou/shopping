import { describe, expect, it } from 'vitest';

import { DEFAULT_PALETTE, findPalette, PALETTES } from '../../../../src/app/theme/palettes';
import { en } from '../../../../src/i18n/messages.en';

describe('palettes', () => {
  it('has a name for every color scheme', () => {
    for (const palette of PALETTES) {
      expect(Object.keys(en)).toContain(`palette.${palette.id}`);
    }
  });

  it('falls back to the default', () => {
    expect(findPalette('nope').id).toBe(DEFAULT_PALETTE);
  });
});
