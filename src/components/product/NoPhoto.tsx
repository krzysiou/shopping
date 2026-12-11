import { useI18n } from '@/i18n/I18n';

/**
 * A full grocery bag, shown where a product has no photo. Its colours are
 * fixed because photo frames stay white in every theme.
 */
const NoPhoto = ({ size }: { size: number }) => {
  const { t } = useI18n();

  return (
    <svg role="img" viewBox="0 0 64 64" width={size * 2.4} style={{ maxWidth: '100%', maxHeight: '100%' }}>
      <title>{t('products.noPhoto')}</title>
      <circle cx="32" cy="32" r="31" fill="#eef5f0" />
      {/* Bread, leaves and a carrot peeking out of the bag. */}
      <rect x="18" y="13" width="9" height="22" rx="4.5" transform="rotate(-18 22.5 24)" fill="#e6b877" />
      <path d="M33 27c-7-3-8-11-5-15 6 1 9 8 5 15Z" fill="#6fae84" />
      <path d="M33 27c0-7 5-12 11-11 0 6-4 11-11 11Z" fill="#8cc49c" />
      <path d="m41 33 3-12c1-2 6-1 6 2l-4 12Z" fill="#ee9350" />
      <path d="m47 21 1-7m0 7 5-5" stroke="#6fae84" strokeWidth="2.5" strokeLinecap="round" />
      <path d="M15 28h34l-3 24a4 4 0 0 1-4 3.500H22a4 4 0 0 1-4-3.500Z" fill="#2f7455" />
      <path d="M15 28h34l-.6 5H15.600Z" fill="#266247" />
      <path d="M26 39c0 8 12 8 12 0" stroke="#eef5f0" strokeWidth="2.5" strokeLinecap="round" fill="none" />
    </svg>
  );
};

export { NoPhoto };
