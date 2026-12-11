import type { Language } from '@/i18n/locale';

import { en } from '@/i18n/messages.en';
import { pl } from '@/i18n/messages.pl';

type MessageKey = keyof typeof en;
type Params = Record<string, string | number>;

const CATALOGS: Record<Language, Record<string, string>> = { en, pl };

const LOCALE_FOR_PLURALS: Record<Language, string> = { en: 'en', pl: 'pl' };

const fill = (template: string, params?: Params): string =>
  params ? template.replace(/\{(\w+)\}/g, (match, name) => String(params[name] ?? match)) : template;

/**
 * Message in `language`, falling back to English and then to the key itself.
 * `{name}` placeholders are replaced from `params`.
 */
const translate = (language: Language, key: string, params?: Params): string =>
  fill(CATALOGS[language][key] ?? en[key as MessageKey] ?? key, params);

/**
 * Plural form of `base`: picks `base.one`, `base.few`, `base.many` or
 * `base.other` by the language's own rules, and fills in `{count}`.
 */
const translatePlural = (language: Language, base: string, count: number, params?: Params): string => {
  const category = new Intl.PluralRules(LOCALE_FOR_PLURALS[language]).select(count);
  const catalog = CATALOGS[language];
  const key = catalog[`${base}.${category}`] !== undefined ? `${base}.${category}` : `${base}.other`;
  return translate(language, key, { count: count.toLocaleString(LOCALE_FOR_PLURALS[language]), ...params });
};

export type { MessageKey, Params };
export { translate, translatePlural };
