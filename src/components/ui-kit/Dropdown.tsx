import type { CSSProperties, KeyboardEvent } from 'react';

import { useCallback, useEffect, useId, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Check, ChevronDown } from 'lucide-react';

import type { Placement } from '@/utils/dropdown';

import { Empty, List, Option, Trigger } from '@/components/ui-kit/Dropdown.styles';
import { useI18n } from '@/i18n/I18n';
import { findByPrefix, placeList } from '@/utils/dropdown';

type DropdownOption = {
  value: string;
  label: string;
};

type Props = {
  value: string;
  options: DropdownOption[];
  onChange: (value: string) => void;
  ariaLabel: string;
  /** Bare text with no box or arrow, for use inside another control. */
  plain?: boolean;
  className?: string;
  style?: CSSProperties;
};

type Anchor = Placement & { left: number; right: number; top: number; bottom: number; width: number };

const TYPEAHEAD_RESET_MS = 700;

/**
 * A themed replacement for the native select. Opens a list below (or above)
 * the button, closes on outside click, scrolling, resizing or Escape, and
 * works from the keyboard: arrows, Home/End, Enter or Space to choose, and
 * typing to jump to an option.
 */
const Dropdown = ({ value, options, onChange, ariaLabel, plain = false, className, style }: Props) => {
  const { t } = useI18n();
  const id = useId();
  const trigger = useRef<HTMLButtonElement>(null);
  const list = useRef<HTMLDivElement>(null);
  const typed = useRef({ text: '', at: 0 });
  const [anchor, setAnchor] = useState<Anchor | null>(null);
  const [active, setActive] = useState(0);

  const selected = options.findIndex(option => option.value === value);
  const open = anchor !== null;
  const optionId = (index: number) => `${id}-option-${index}`;

  const close = useCallback((refocus = false) => {
    setAnchor(null);
    if (refocus) {
      trigger.current?.focus();
    }
  }, []);

  const show = () => {
    const button = trigger.current;
    if (!button) {
      return;
    }
    const rect = button.getBoundingClientRect();
    const placement = placeList(rect, { width: window.innerWidth, height: window.innerHeight }, options.length);
    // A bare dropdown (the month picker) opens centered under itself.
    const listWidth = Math.max(rect.width, 200);
    const centered = Math.min(
      Math.max(rect.left + rect.width / 2 - listWidth / 2, 8),
      Math.max(8, window.innerWidth - listWidth - 8),
    );
    setAnchor({
      ...placement,
      alignRight: plain ? false : placement.alignRight,
      left: plain ? centered : rect.left,
      right: window.innerWidth - rect.right,
      top: rect.bottom + 4,
      bottom: window.innerHeight - rect.top + 4,
      width: rect.width,
    });
    setActive(Math.max(0, selected));
  };

  const choose = (index: number) => {
    const option = options[index];
    if (option) {
      onChange(option.value);
    }
    close(true);
  };

  useEffect(() => {
    if (!open) {
      return;
    }

    const outside = (event: MouseEvent) => {
      const target = event.target as Node;
      if (!list.current?.contains(target) && !trigger.current?.contains(target)) {
        close();
      }
    };
    const scrolled = (event: Event) => {
      if (!list.current?.contains(event.target as Node)) {
        close();
      }
    };
    const leave = () => close();

    document.addEventListener('mousedown', outside);
    document.addEventListener('scroll', scrolled, true);
    window.addEventListener('resize', leave);
    window.addEventListener('blur', leave);
    return () => {
      document.removeEventListener('mousedown', outside);
      document.removeEventListener('scroll', scrolled, true);
      window.removeEventListener('resize', leave);
      window.removeEventListener('blur', leave);
    };
  }, [open, close]);

  useEffect(() => {
    if (open) {
      list.current?.querySelector(`[id="${optionId(active)}"]`)?.scrollIntoView({ block: 'nearest' });
    }
  });

  const onKeyDown = (event: KeyboardEvent<HTMLButtonElement>) => {
    const last = options.length - 1;

    if (!open) {
      if (['ArrowDown', 'ArrowUp', 'Enter', ' '].includes(event.key)) {
        event.preventDefault();
        show();
      }
      return;
    }

    switch (event.key) {
      case 'ArrowDown':
        event.preventDefault();
        setActive(current => Math.min(last, current + 1));
        return;
      case 'ArrowUp':
        event.preventDefault();
        setActive(current => Math.max(0, current - 1));
        return;
      case 'Home':
        event.preventDefault();
        setActive(0);
        return;
      case 'End':
        event.preventDefault();
        setActive(Math.max(0, last));
        return;
      case 'Enter':
      case ' ':
        event.preventDefault();
        choose(active);
        return;
      case 'Escape':
        // Keep a surrounding dialog open: this Escape only closes the list.
        event.preventDefault();
        event.stopPropagation();
        close(true);
        return;
      case 'Tab':
        close();
        return;
      default:
    }

    if (event.key.length === 1 && !event.metaKey && !event.ctrlKey && !event.altKey) {
      const now = Date.now();
      const text = now - typed.current.at > TYPEAHEAD_RESET_MS ? event.key : typed.current.text + event.key;
      typed.current = { text, at: now };
      const found = findByPrefix(
        options.map(option => option.label),
        text,
        active,
      );
      if (found >= 0) {
        setActive(found);
      }
    }
  };

  const position: CSSProperties | undefined = anchor
    ? {
        width: Math.max(anchor.width, 200),
        maxHeight: anchor.maxHeight,
        ...(anchor.above ? { bottom: anchor.bottom } : { top: anchor.top }),
        ...(anchor.alignRight ? { right: anchor.right } : { left: anchor.left }),
      }
    : undefined;

  return (
    <>
      <Trigger
        ref={trigger}
        $plain={plain}
        className={className}
        style={style}
        role="combobox"
        aria-label={ariaLabel}
        aria-haspopup="listbox"
        aria-expanded={open}
        aria-controls={`${id}-list`}
        aria-activedescendant={open ? optionId(active) : undefined}
        onClick={() => (open ? close() : show())}
        onKeyDown={onKeyDown}
      >
        <span className="label">{options[selected]?.label ?? ''}</span>
        {plain ? null : <ChevronDown className="chevron" size={15} aria-hidden="true" />}
      </Trigger>

      {open
        ? createPortal(
            <List ref={list} id={`${id}-list`} role="listbox" aria-label={ariaLabel} style={position}>
              {options.length === 0 ? <Empty>{t('dropdown.empty')}</Empty> : null}
              {options.map((option, index) => (
                <Option
                  key={option.value}
                  id={optionId(index)}
                  role="option"
                  aria-selected={index === selected}
                  data-active={index === active}
                  onMouseMove={() => active !== index && setActive(index)}
                  onMouseDown={event => event.preventDefault()}
                  onClick={() => choose(index)}
                >
                  <span>{option.label}</span>
                  {index === selected ? <Check className="check" size={15} aria-hidden="true" /> : null}
                </Option>
              ))}
            </List>,
            document.body,
          )
        : null}
    </>
  );
};

export type { DropdownOption };
export { Dropdown };
