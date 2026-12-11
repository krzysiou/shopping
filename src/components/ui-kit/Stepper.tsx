import { Minus, Plus, Trash2 } from 'lucide-react';

import { StepperBox } from '@/components/ui-kit/Stepper.styles';
import { useI18n } from '@/i18n/I18n';

const MAX_QUANTITY = 99;

type Props = {
  quantity: number;
  onChange: (quantity: number) => void;
  /** Lets the minus button take the last one away. */
  onRemove?: () => void;
  /** Spread across the space it is given. */
  wide?: boolean;
  /** Text after the number, such as "on list". */
  caption?: string;
  name: string;
};

/**
 * One less, how many, one more.
 */
const Stepper = ({ quantity, onChange, onRemove, wide = false, caption, name }: Props) => {
  const { t } = useI18n();
  const removes = quantity <= 1 && onRemove !== undefined;

  return (
    <StepperBox $wide={wide} role="group" aria-label={t('stepper.quantityOf', { name })}>
      <button
        type="button"
        disabled={quantity <= 1 && !onRemove}
        onClick={() => (removes ? onRemove() : onChange(quantity - 1))}
        aria-label={removes ? t('editor.remove', { name }) : t('editor.less')}
        title={removes ? t('editor.remove', { name }) : t('editor.less')}
      >
        {removes ? <Trash2 size={14} /> : <Minus size={14} />}
      </button>
      <span>{caption ? `${quantity} ${caption}` : quantity}</span>
      <button
        type="button"
        disabled={quantity >= MAX_QUANTITY}
        onClick={() => onChange(quantity + 1)}
        aria-label={t('editor.more')}
        title={t('editor.more')}
      >
        <Plus size={14} />
      </button>
    </StepperBox>
  );
};

export { MAX_QUANTITY, Stepper };
