type Language = 'en' | 'pl';
type LanguagePreference = 'system' | Language;

const LOCALES: Record<Language, string> = { en: 'en-GB', pl: 'pl-PL' };

let current: Language = 'en';

/**
 * The language of the interface, for formatters outside React components.
 * Only text and dates follow it: prices are always written the Polish way,
 * as the shop prints them.
 */
const setLanguage = (language: Language): void => {
  current = language;
};

const getLanguage = (): Language => current;

/**
 * BCP 47 locale for dates and plurals in the current language.
 */
const getLocale = (): string => LOCALES[current];

/**
 * "system" resolves to Polish for Polish systems and English otherwise.
 */
const resolveLanguage = (
  preference: LanguagePreference,
  systemLocale: string = typeof navigator === 'undefined' ? 'en' : navigator.language,
): Language => {
  if (preference !== 'system') {
    return preference;
  }
  return systemLocale.toLowerCase().startsWith('pl') ? 'pl' : 'en';
};

export type { Language, LanguagePreference };
export { getLanguage, getLocale, LOCALES, resolveLanguage, setLanguage };
