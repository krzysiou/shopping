import { describe, expect, it } from 'vitest';

import { en } from '../../../src/i18n/messages.en';
import { pl } from '../../../src/i18n/messages.pl';
import { translatePlural } from '../../../src/i18n/translate';

const placeholders = (text: string) => [...text.matchAll(/\{(\w+)\}/g)].map(match => match[1]).sort();

describe('messages', () => {
  it('translates every message with the same placeholders', () => {
    for (const [key, english] of Object.entries(en)) {
      const polish = (pl as Record<string, string>)[key];
      expect(polish, key).toBeTruthy();
      expect(placeholders(polish ?? ''), key).toEqual(placeholders(english));
    }
  });

  it('picks Polish plural forms', () => {
    expect([1, 3, 5].map(count => translatePlural('pl', 'leaflets.pages', count))).toEqual([
      '1 strona',
      '3 strony',
      '5 stron',
    ]);
  });
});
