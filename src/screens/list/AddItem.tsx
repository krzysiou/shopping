import type { KeyboardEvent } from 'react';

import { useEffect, useId, useRef, useState } from 'react';
import { Plus } from 'lucide-react';

import type { Offer } from '@/services/tauri-bridge/types';

import { useBasket } from '@/app/state/Basket';
import { useRefresh } from '@/app/state/Refresh';
import { ProductImage } from '@/components/product/ProductImage';
import { Input } from '@/components/ui-kit/Form.styles';
import { useDebouncedValue } from '@/hooks/UseDebouncedValue';
import { useResource } from '@/hooks/UseResource';
import { useShortcut } from '@/hooks/UseShortcut';
import { useI18n } from '@/i18n/I18n';
import { AddBox, Suggestion, Suggestions } from '@/screens/list/ListScreen.styles';
import { api } from '@/services/tauri-bridge/commands';
import { formatPrice } from '@/utils/money';

const SUGGESTED = 6;

/**
 * One field to add anything: what is typed becomes an item of its own, and
 * products on offer that match are suggested under it.
 */
const AddItem = ({ listId }: { listId: number }) => {
  const { t } = useI18n();
  const { progress } = useRefresh();
  const { addOffer, addCustom } = useBasket();
  const [text, setText] = useState('');
  const [open, setOpen] = useState(false);
  const [active, setActive] = useState(0);
  const input = useRef<HTMLInputElement>(null);
  const id = useId();
  useShortcut('f', () => input.current?.select());

  const query = useDebouncedValue(text.trim(), 150);
  const filter = { search: query, category: '', leafletUuid: '', limit: SUGGESTED };
  const found = useResource(`suggest:${progress.revision}:${query}`, async () =>
    query === '' ? null : api.listOffers(filter),
  );
  const offers = query === '' || text.trim() === '' ? [] : (found.data?.items ?? []);
  const shown = open && text.trim() !== '';
  const last = offers.length;

  useEffect(() => {
    void query;
    setActive(0);
  }, [query]);

  // The first choice is the typed text; the rest are the suggestions.
  const choose = (index: number) => {
    const offer: Offer | undefined = offers[index - 1];
    if (offer) {
      addOffer(offer, listId);
    } else if (text.trim() !== '') {
      addCustom(text.trim(), listId);
    }
    setText('');
    setActive(0);
    input.current?.focus();
  };

  const onKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault();
      setOpen(true);
      setActive(current => Math.max(0, Math.min(last, current + (event.key === 'ArrowDown' ? 1 : -1))));
    } else if (event.key === 'Enter') {
      choose(shown ? active : 0);
    } else if (event.key === 'Escape') {
      setText('');
    }
  };

  return (
    <AddBox>
      <Plus size={17} aria-hidden="true" />
      <Input
        ref={input}
        value={text}
        placeholder={t('list.add')}
        aria-label={t('list.add')}
        role="combobox"
        aria-expanded={shown}
        aria-controls={id}
        aria-autocomplete="list"
        aria-activedescendant={shown ? `${id}-${active}` : undefined}
        maxLength={300}
        onChange={event => {
          setText(event.target.value);
          setOpen(true);
        }}
        onFocus={() => setOpen(true)}
        onBlur={() => setOpen(false)}
        onKeyDown={onKeyDown}
      />
      {shown ? (
        <Suggestions id={id} role="listbox">
          <Suggestion
            id={`${id}-0`}
            role="option"
            aria-selected={active === 0}
            onMouseDown={event => event.preventDefault()}
            onClick={() => choose(0)}
          >
            <span className="picture">
              <Plus size={17} />
            </span>
            <span className="name">{t('list.addOwn', { name: text.trim() })}</span>
          </Suggestion>
          {offers.map((offer, index) => (
            <Suggestion
              key={offer.id}
              id={`${id}-${index + 1}`}
              role="option"
              aria-selected={active === index + 1}
              onMouseDown={event => event.preventDefault()}
              onClick={() => choose(index + 1)}
            >
              <span className="picture">
                <ProductImage picture={offer.picture} size={16} />
              </span>
              <span className="name">{offer.title}</span>
              <strong>{offer.priceCents === null ? '' : formatPrice(offer.priceCents)}</strong>
            </Suggestion>
          ))}
        </Suggestions>
      ) : null}
    </AddBox>
  );
};

export { AddItem };
