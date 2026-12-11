import type { Validity } from '@/utils/validity';

import { useI18n } from '@/i18n/I18n';
import { shortDate, weekDate } from '@/utils/dates';

const ONE_DAY = {
  today: 'promo.todayOnly',
  tomorrow: 'promo.tomorrowOnly',
  day: 'promo.dayOnly',
} as const;

/**
 * Says when an offer holds, such as "Tomorrow only (Sun 6 Dec)" or
 * "Until 9 Dec".
 */
const useValidityText = (): ((validity: Validity | null) => string) => {
  const { t } = useI18n();

  return validity => {
    if (validity === null) {
      return '';
    }
    if (validity.kind === 'ended') {
      return t('promo.ended');
    }
    if (validity.kind === 'from' || validity.kind === 'until') {
      return t(validity.kind === 'from' ? 'promo.from' : 'promo.until', { date: shortDate(validity.date) });
    }
    return t(ONE_DAY[validity.kind], { date: weekDate(validity.date) });
  };
};

export { useValidityText };
