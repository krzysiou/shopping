import { useEffect, useState } from 'react';
import { BookOpen, X } from 'lucide-react';

import type { ListItem } from '@/services/tauri-bridge/types';

import { useBasket } from '@/app/state/Basket';
import { useNavigation } from '@/app/state/Navigation';
import { ItemPriceLine } from '@/components/basket/ItemPriceLine';
import { ProductImage } from '@/components/product/ProductImage';
import { IconButton } from '@/components/ui-kit/Button.styles';
import { Stepper } from '@/components/ui-kit/Stepper';
import { useI18n } from '@/i18n/I18n';
import { Check, Item, ItemText, Note, Thumb } from '@/screens/list/ListScreen.styles';

/**
 * One thing on the list: tick, quantity, note and its current offer.
 */
const ItemRow = ({ item, listId }: { item: ListItem; listId: number }) => {
  const { t } = useI18n();
  const { navigate } = useNavigation();
  const { updateItem, removeItems } = useBasket();
  const [note, setNote] = useState(item.note);
  useEffect(() => setNote(item.note), [item.note]);

  const { leafletUuid = null, page = null } = item.offer ?? {};

  const commitNote = () => {
    if (note.trim() !== item.note) {
      updateItem(item, { note: note.trim() });
    }
  };

  return (
    <Item $checked={item.checked}>
      <Check>
        <input
          type="checkbox"
          checked={item.checked}
          onChange={event => updateItem(item, { checked: event.target.checked })}
          aria-label={t('editor.bought', { name: item.name })}
        />
      </Check>
      <Thumb>
        <ProductImage picture={item.picture} size={22} />
      </Thumb>
      <ItemText $checked={item.checked}>
        <span>{item.name}</span>
        {item.offer ? <ItemPriceLine offer={item.offer} /> : null}
        <Note
          value={note}
          maxLength={200}
          placeholder={t('editor.addNote')}
          aria-label={t('editor.noteFor', { name: item.name })}
          onChange={event => setNote(event.target.value)}
          onBlur={commitNote}
          onKeyDown={event => event.key === 'Enter' && event.currentTarget.blur()}
        />
      </ItemText>
      {leafletUuid !== null && page !== null ? (
        <IconButton
          onClick={() => navigate({ name: 'leaflet', uuid: leafletUuid, page })}
          title={t('promo.seePage', { page })}
          aria-label={t('promo.seePage', { page })}
        >
          <BookOpen size={16} />
        </IconButton>
      ) : (
        <span />
      )}
      <Stepper name={item.name} quantity={item.quantity} onChange={quantity => updateItem(item, { quantity })} />
      <IconButton
        onClick={() => removeItems(listId, [item])}
        title={t('editor.remove', { name: item.name })}
        aria-label={t('editor.remove', { name: item.name })}
      >
        <X size={16} />
      </IconButton>
    </Item>
  );
};

export { ItemRow };
