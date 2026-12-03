import { useEffect, useId, useMemo, useRef, useState, type KeyboardEvent, type ReactNode } from 'react';
import { createPortal } from 'react-dom';
import { Check, ChevronDown, Search, X } from 'lucide-react';

import { cn } from '../../lib/utils';
import { usePopover } from './usePopover';

export interface SelectOption {
    value: string;
    label: string;
    disabled?: boolean;
}

interface Props {
    value: string;
    onChange: (value: string) => void;
    options: SelectOption[];
    id?: string;
    placeholder?: string;
    searchPlaceholder?: string;
    searchable?: boolean;
    disabled?: boolean;
    className?: string;
    panelClassName?: string;
    tone?: 'light' | 'dark';
    leadingIcon?: ReactNode;
    ariaLabel?: string;
    emptyMessage?: string;
}

function firstEnabledIndex(options: SelectOption[]): number {
    return options.findIndex((option) => !option.disabled);
}

function lastEnabledIndex(options: SelectOption[]): number {
    for (let index = options.length - 1; index >= 0; index -= 1) {
        if (!options[index].disabled) return index;
    }

    return -1;
}

export default function Select({
    value,
    onChange,
    options,
    id,
    placeholder = 'Select an option',
    searchPlaceholder = 'Search…',
    searchable,
    disabled = false,
    className,
    panelClassName,
    tone = 'light',
    leadingIcon,
    ariaLabel,
    emptyMessage = 'No options match your search.',
}: Props) {
    const [open, setOpen] = useState(false);
    const [query, setQuery] = useState('');
    const [activeIndex, setActiveIndex] = useState(-1);
    const listId = useId();
    const searchRef = useRef<HTMLInputElement>(null);
    const optionRefs = useRef<Array<HTMLButtonElement | null>>([]);
    const canSearch = searchable ?? options.length > 7;
    const { panelRef, style, triggerRef } = usePopover(open, () => setOpen(false), {
        align: 'auto',
        minWidth: 208,
        maxWidth: 420,
    });

    const filtered = useMemo(() => {
        const needle = query.trim().toLowerCase();

        if (!needle) return options;

        return options.filter((option) => option.label.toLowerCase().includes(needle));
    }, [options, query]);

    const selected = options.find((option) => option.value === value);

    useEffect(() => {
        if (!open || !canSearch) return;

        const frame = requestAnimationFrame(() => searchRef.current?.focus());

        return () => cancelAnimationFrame(frame);
    }, [canSearch, open]);

    useEffect(() => {
        if (!open || activeIndex < 0) return;

        optionRefs.current[activeIndex]?.scrollIntoView({ block: 'nearest' });
    }, [activeIndex, open]);

    function openPanel() {
        if (disabled) return;

        const selectedIndex = options.findIndex((option) => option.value === value && !option.disabled);

        setQuery('');
        setActiveIndex(selectedIndex >= 0 ? selectedIndex : firstEnabledIndex(options));
        setOpen(true);
    }

    function closePanel() {
        setOpen(false);
        setQuery('');
    }

    function choose(option: SelectOption) {
        if (option.disabled) return;

        onChange(option.value);
        closePanel();
        triggerRef.current?.focus();
    }

    function move(direction: 1 | -1) {
        if (filtered.length === 0) return;

        let next = activeIndex < 0 ? (direction === 1 ? -1 : 0) : activeIndex;

        for (let step = 0; step < filtered.length; step += 1) {
            next = (next + direction + filtered.length) % filtered.length;

            if (!filtered[next].disabled) {
                setActiveIndex(next);
                return;
            }
        }
    }

    function onQueryChange(next: string) {
        const needle = next.trim().toLowerCase();
        const matches = needle ? options.filter((option) => option.label.toLowerCase().includes(needle)) : options;

        setQuery(next);
        setActiveIndex(firstEnabledIndex(matches));
    }

    function onKeyDown(event: KeyboardEvent<HTMLDivElement>) {
        if (!open) {
            if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
                event.preventDefault();
                openPanel();
            }

            return;
        }

        switch (event.key) {
            case 'ArrowDown':
                event.preventDefault();
                move(1);
                break;
            case 'ArrowUp':
                event.preventDefault();
                move(-1);
                break;
            case 'Home':
                event.preventDefault();
                setActiveIndex(firstEnabledIndex(filtered));
                break;
            case 'End':
                event.preventDefault();
                setActiveIndex(lastEnabledIndex(filtered));
                break;
            case 'Enter':
                event.preventDefault();

                if (activeIndex >= 0 && filtered[activeIndex] && !filtered[activeIndex].disabled) {
                    choose(filtered[activeIndex]);
                }
                break;
            case 'Tab':
                event.preventDefault();
                closePanel();
                triggerRef.current?.focus();
                break;
        }
    }

    return (
        <div className="relative" onKeyDown={onKeyDown}>
            <button
                ref={triggerRef}
                id={id}
                type="button"
                disabled={disabled}
                onClick={() => (open ? closePanel() : openPanel())}
                aria-haspopup="listbox"
                aria-expanded={open}
                aria-controls={open ? listId : undefined}
                aria-label={ariaLabel}
                className={cn(
                    'relative flex w-full items-center gap-2 pr-9 text-left outline-none transition focus-visible:border-accent disabled:cursor-not-allowed disabled:opacity-50',
                    className,
                )}
            >
                {leadingIcon && <span className="shrink-0 opacity-60">{leadingIcon}</span>}
                <span
                    className={cn(
                        'min-w-0 flex-1 truncate',
                        !selected && (tone === 'dark' ? 'text-white/35' : 'text-muted/70'),
                    )}
                >
                    {selected?.label ?? placeholder}
                </span>
                <ChevronDown
                    className={cn(
                        'pointer-events-none absolute right-3 top-1/2 size-4 -translate-y-1/2 opacity-50 transition',
                        open && 'rotate-180',
                    )}
                />
            </button>

            {open &&
                typeof document !== 'undefined' &&
                createPortal(
                    <div
                        ref={panelRef}
                        style={style}
                        className={cn(
                            'flex flex-col overflow-hidden rounded-2xl border shadow-2xl',
                            tone === 'dark'
                                ? 'border-white/10 bg-[#141416] text-[#f4f0e8]'
                                : 'border-line bg-surface text-ink',
                            panelClassName,
                        )}
                    >
                        {canSearch && (
                            <div
                                className={cn(
                                    'flex shrink-0 items-center gap-2 border-b px-3',
                                    tone === 'dark' ? 'border-white/10' : 'border-line',
                                )}
                            >
                                <Search className="size-4 shrink-0 opacity-40" />
                                <input
                                    ref={searchRef}
                                    value={query}
                                    onChange={(event) => onQueryChange(event.target.value)}
                                    placeholder={searchPlaceholder}
                                    role="combobox"
                                    aria-label={searchPlaceholder}
                                    aria-autocomplete="list"
                                    aria-expanded={open}
                                    aria-controls={listId}
                                    aria-activedescendant={
                                        activeIndex >= 0 ? `${listId}-option-${activeIndex}` : undefined
                                    }
                                    className={cn(
                                        'h-10 min-w-0 flex-1 bg-transparent text-sm outline-none',
                                        tone === 'dark' ? 'placeholder:text-white/25' : 'placeholder:text-muted/70',
                                    )}
                                />
                                {query && (
                                    <button
                                        type="button"
                                        onClick={() => onQueryChange('')}
                                        className="flex size-6 shrink-0 items-center justify-center rounded-full opacity-50 transition hover:opacity-100"
                                        aria-label="Clear search"
                                    >
                                        <X className="size-3.5" />
                                    </button>
                                )}
                            </div>
                        )}

                        <div
                            id={listId}
                            role="listbox"
                            aria-label={ariaLabel}
                            className="min-h-0 flex-1 overflow-y-auto p-1.5"
                        >
                            {filtered.length === 0 && (
                                <p
                                    className={cn(
                                        'px-2.5 py-6 text-center text-xs',
                                        tone === 'dark' ? 'text-white/35' : 'text-muted',
                                    )}
                                >
                                    {emptyMessage}
                                </p>
                            )}

                            {filtered.map((option, index) => {
                                const isSelected = option.value === value;
                                const isActive = index === activeIndex;

                                return (
                                    <button
                                        key={option.value}
                                        id={`${listId}-option-${index}`}
                                        ref={(node) => {
                                            optionRefs.current[index] = node;
                                        }}
                                        type="button"
                                        role="option"
                                        aria-selected={isSelected}
                                        disabled={option.disabled}
                                        onMouseEnter={() => {
                                            if (!option.disabled) setActiveIndex(index);
                                        }}
                                        onClick={() => choose(option)}
                                        className={cn(
                                            'flex w-full items-center gap-2 rounded-xl px-2.5 py-2 text-left text-sm transition',
                                            isActive && (tone === 'dark' ? 'bg-white/10' : 'bg-panel'),
                                            !isActive && (tone === 'dark' ? 'hover:bg-white/5' : 'hover:bg-panel/60'),
                                            isSelected && 'font-semibold',
                                            option.disabled && 'cursor-not-allowed opacity-40 hover:bg-transparent',
                                        )}
                                    >
                                        <span className="min-w-0 flex-1 truncate">{option.label}</span>
                                        {isSelected && <Check className="size-4 shrink-0 text-accent" />}
                                    </button>
                                );
                            })}
                        </div>
                    </div>,
                    document.body,
                )}
        </div>
    );
}
