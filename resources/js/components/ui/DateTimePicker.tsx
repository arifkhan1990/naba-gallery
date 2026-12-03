import { useEffect, useMemo, useRef, useState, type KeyboardEvent } from 'react';
import { createPortal } from 'react-dom';
import { CalendarDays, ChevronDown, ChevronLeft, ChevronRight, Clock3 } from 'lucide-react';

import { cn } from '../../lib/utils';
import { usePopover } from './usePopover';

interface Props {
    value: string;
    onChange: (value: string) => void;
    id?: string;
    placeholder?: string;
    disabled?: boolean;
    clearable?: boolean;
    className?: string;
    panelClassName?: string;
    tone?: 'light' | 'dark';
    ariaLabel?: string;
}

const weekdayLabels = ['Su', 'Mo', 'Tu', 'We', 'Th', 'Fr', 'Sa'];
const monthFormatter = new Intl.DateTimeFormat('en', { month: 'long', year: 'numeric' });
const displayFormatter = new Intl.DateTimeFormat('en', { dateStyle: 'medium', timeStyle: 'short' });
const dayFormatter = new Intl.DateTimeFormat('en', { dateStyle: 'full' });

function pad(value: number): string {
    return String(value).padStart(2, '0');
}

function parseLocal(value: string): Date | null {
    if (!value) return null;

    const date = new Date(value.length === 16 ? `${value}:00` : value);

    return Number.isNaN(date.getTime()) ? null : date;
}

function toLocalValue(date: Date, hours: number, minutes: number): string {
    return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}T${pad(hours)}:${pad(minutes)}`;
}

function startOfDay(value: Date): Date {
    return new Date(value.getFullYear(), value.getMonth(), value.getDate());
}

function addDays(value: Date, days: number): Date {
    return new Date(value.getFullYear(), value.getMonth(), value.getDate() + days);
}

function sameDay(left: Date, right: Date): boolean {
    return (
        left.getFullYear() === right.getFullYear() &&
        left.getMonth() === right.getMonth() &&
        left.getDate() === right.getDate()
    );
}

export default function DateTimePicker({
    value,
    onChange,
    id,
    placeholder = 'Choose a date and time',
    disabled = false,
    clearable = true,
    className,
    panelClassName,
    tone = 'light',
    ariaLabel,
}: Props) {
    const parsed = parseLocal(value);
    const [open, setOpen] = useState(false);
    const [view, setView] = useState(() => {
        const anchor = parsed ?? new Date();

        return new Date(anchor.getFullYear(), anchor.getMonth(), 1);
    });
    const [hourText, setHourText] = useState(() => pad(parsed?.getHours() ?? new Date().getHours()));
    const [minuteText, setMinuteText] = useState(() => pad(parsed?.getMinutes() ?? new Date().getMinutes()));
    const [focusedDay, setFocusedDay] = useState(() => startOfDay(parsed ?? new Date()));
    const focusDayOnOpen = useRef(false);
    const shouldFocusDay = useRef(false);
    const dayRefs = useRef(new Map<string, HTMLButtonElement>());
    const { panelRef, style, triggerRef } = usePopover(open, () => setOpen(false), {
        align: 'auto',
        width: 304,
        maxWidth: 340,
    });

    const days = useMemo(() => {
        const first = new Date(view.getFullYear(), view.getMonth(), 1);
        const start = addDays(first, -first.getDay());

        return Array.from({ length: 42 }, (_, index) => addDays(start, index));
    }, [view]);

    useEffect(() => {
        if (!open || (!focusDayOnOpen.current && !shouldFocusDay.current)) return;

        focusDayOnOpen.current = false;
        shouldFocusDay.current = false;

        const frame = requestAnimationFrame(() => dayRefs.current.get(focusedDay.toDateString())?.focus());

        return () => cancelAnimationFrame(frame);
    }, [focusedDay, open]);

    function safeHour(): number {
        const number = Number(hourText);

        if (hourText !== '' && Number.isFinite(number)) return Math.min(23, Math.max(0, number));

        return parsed?.getHours() ?? new Date().getHours();
    }

    function safeMinute(): number {
        const number = Number(minuteText);

        if (minuteText !== '' && Number.isFinite(number)) return Math.min(59, Math.max(0, number));

        return parsed?.getMinutes() ?? new Date().getMinutes();
    }

    function toggle() {
        if (disabled) return;

        if (!open) {
            const now = new Date();
            const anchor = parsed ?? now;

            setView(new Date(anchor.getFullYear(), anchor.getMonth(), 1));
            setFocusedDay(startOfDay(anchor));
            setHourText(pad(parsed?.getHours() ?? now.getHours()));
            setMinuteText(pad(parsed?.getMinutes() ?? now.getMinutes()));
            focusDayOnOpen.current = true;
        }

        setOpen((current) => !current);
    }

    function closePanel() {
        setOpen(false);
        triggerRef.current?.focus();
    }

    function chooseDay(day: Date) {
        const date = startOfDay(day);

        setFocusedDay(date);
        setView(new Date(date.getFullYear(), date.getMonth(), 1));
        onChange(toLocalValue(date, safeHour(), safeMinute()));
    }

    function chooseNow() {
        const now = new Date();

        setView(new Date(now.getFullYear(), now.getMonth(), 1));
        setFocusedDay(startOfDay(now));
        setHourText(pad(now.getHours()));
        setMinuteText(pad(now.getMinutes()));
        onChange(toLocalValue(now, now.getHours(), now.getMinutes()));
    }

    function clear() {
        onChange('');
        closePanel();
    }

    function changeHour(text: string) {
        const digits = text.replace(/\D/g, '').slice(0, 2);

        setHourText(digits);

        const hours = Number(digits);

        if (digits === '' || hours < 0 || hours > 23) return;

        onChange(toLocalValue(parseLocal(value) ?? new Date(), hours, safeMinute()));
    }

    function changeMinute(text: string) {
        const digits = text.replace(/\D/g, '').slice(0, 2);

        setMinuteText(digits);

        const minutes = Number(digits);

        if (digits === '' || minutes < 0 || minutes > 59) return;

        onChange(toLocalValue(parseLocal(value) ?? new Date(), safeHour(), minutes));
    }

    function normalizeHour() {
        const hours = safeHour();

        setHourText(pad(hours));

        if (value) onChange(toLocalValue(parseLocal(value) ?? new Date(), hours, safeMinute()));
    }

    function normalizeMinute() {
        const minutes = safeMinute();

        setMinuteText(pad(minutes));

        if (value) onChange(toLocalValue(parseLocal(value) ?? new Date(), safeHour(), minutes));
    }

    function shiftMonth(offset: number) {
        const target = new Date(view.getFullYear(), view.getMonth() + offset, 1);
        const selected = parseLocal(value);
        const keepSelection =
            selected && selected.getFullYear() === target.getFullYear() && selected.getMonth() === target.getMonth();

        setView(target);
        setFocusedDay(keepSelection ? startOfDay(selected) : target);
    }

    function onCalendarKeyDown(event: KeyboardEvent<HTMLDivElement>) {
        const moves: Record<string, number> = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -7, ArrowDown: 7 };
        const move = moves[event.key];

        if (move === undefined) return;

        event.preventDefault();

        const next = addDays(focusedDay, move);

        shouldFocusDay.current = true;
        setFocusedDay(next);

        if (next.getMonth() !== view.getMonth() || next.getFullYear() !== view.getFullYear()) {
            setView(new Date(next.getFullYear(), next.getMonth(), 1));
        }
    }

    const display = parsed ? displayFormatter.format(parsed) : '';
    const tonePanel =
        tone === 'dark' ? 'border-white/10 bg-[#141416] text-[#f4f0e8]' : 'border-line bg-surface text-ink';
    const toneDivider = tone === 'dark' ? 'border-white/10' : 'border-line';
    const toneHover = tone === 'dark' ? 'hover:bg-white/10' : 'hover:bg-panel';
    const toneInput = tone === 'dark' ? 'border-white/10 bg-black/20' : 'border-line bg-canvas';
    const toneMuted = tone === 'dark' ? 'text-white/40' : 'text-muted';
    const iconButton = cn(
        'flex size-8 items-center justify-center rounded-lg outline-none transition focus-visible:ring-2 focus-visible:ring-accent/50',
        toneHover,
    );
    const doneButton =
        tone === 'dark'
            ? 'bg-white text-black hover:bg-white/90'
            : 'bg-ink text-canvas hover:bg-accent hover:text-accent-ink';

    return (
        <div className="relative">
            <button
                ref={triggerRef}
                id={id}
                type="button"
                disabled={disabled}
                onClick={toggle}
                aria-haspopup="dialog"
                aria-expanded={open}
                aria-label={ariaLabel}
                className={cn(
                    'relative flex w-full items-center gap-2 pr-9 text-left outline-none transition focus-visible:border-accent disabled:cursor-not-allowed disabled:opacity-50',
                    className,
                )}
            >
                <CalendarDays className="size-4 shrink-0 opacity-50" />
                <span
                    className={cn(
                        'min-w-0 flex-1 truncate',
                        !parsed && (tone === 'dark' ? 'text-white/35' : 'text-muted/70'),
                    )}
                >
                    {display || placeholder}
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
                        role="dialog"
                        aria-label={ariaLabel ? `${ariaLabel} picker` : 'Choose date and time'}
                        className={cn('overflow-y-auto rounded-2xl border p-3 shadow-2xl', tonePanel, panelClassName)}
                    >
                        <div className="flex items-center justify-between">
                            <button
                                type="button"
                                onClick={() => shiftMonth(-1)}
                                className={iconButton}
                                aria-label="Previous month"
                            >
                                <ChevronLeft className="size-4" />
                            </button>
                            <p className="text-sm font-semibold">{monthFormatter.format(view)}</p>
                            <button
                                type="button"
                                onClick={() => shiftMonth(1)}
                                className={iconButton}
                                aria-label="Next month"
                            >
                                <ChevronRight className="size-4" />
                            </button>
                        </div>

                        <div className="mt-3 grid grid-cols-7 gap-0.5" onKeyDown={onCalendarKeyDown}>
                            {weekdayLabels.map((label) => (
                                <span
                                    key={label}
                                    className={cn(
                                        'py-1 text-center text-[10px] font-semibold uppercase tracking-wide',
                                        toneMuted,
                                    )}
                                >
                                    {label}
                                </span>
                            ))}

                            {days.map((day) => {
                                const isSelected = parsed ? sameDay(day, parsed) : false;
                                const isToday = sameDay(day, new Date());
                                const inMonth = day.getMonth() === view.getMonth();
                                const isFocused = sameDay(day, focusedDay);

                                return (
                                    <button
                                        key={day.toISOString()}
                                        ref={(node) => {
                                            if (node) {
                                                dayRefs.current.set(day.toDateString(), node);
                                            } else {
                                                dayRefs.current.delete(day.toDateString());
                                            }
                                        }}
                                        type="button"
                                        tabIndex={isFocused ? 0 : -1}
                                        onClick={() => chooseDay(day)}
                                        aria-pressed={isSelected}
                                        aria-label={dayFormatter.format(day)}
                                        className={cn(
                                            'flex h-8 w-full items-center justify-center rounded-lg text-xs tabular-nums outline-none transition focus-visible:ring-2 focus-visible:ring-accent/50',
                                            !inMonth && 'opacity-35',
                                            isSelected ? 'bg-accent font-semibold text-accent-ink' : toneHover,
                                            isToday && !isSelected && 'ring-1 ring-accent/40',
                                        )}
                                    >
                                        {day.getDate()}
                                    </button>
                                );
                            })}
                        </div>

                        <div className={cn('mt-3 flex items-center justify-between gap-2 border-t pt-3', toneDivider)}>
                            <span
                                className={cn(
                                    'flex items-center gap-1.5 text-[10px] font-semibold uppercase tracking-[0.14em]',
                                    toneMuted,
                                )}
                            >
                                <Clock3 className="size-3.5" />
                                Time
                            </span>
                            <div className={cn('flex items-center gap-1 rounded-xl border px-2 py-1', toneInput)}>
                                <input
                                    value={hourText}
                                    onChange={(event) => changeHour(event.target.value)}
                                    onBlur={normalizeHour}
                                    onKeyDown={(event) => {
                                        if (event.key === 'Enter') event.preventDefault();
                                    }}
                                    inputMode="numeric"
                                    maxLength={2}
                                    aria-label="Hour (24-hour)"
                                    className="w-6 bg-transparent text-center text-sm tabular-nums outline-none"
                                />
                                <span className={toneMuted}>:</span>
                                <input
                                    value={minuteText}
                                    onChange={(event) => changeMinute(event.target.value)}
                                    onBlur={normalizeMinute}
                                    onKeyDown={(event) => {
                                        if (event.key === 'Enter') event.preventDefault();
                                    }}
                                    inputMode="numeric"
                                    maxLength={2}
                                    aria-label="Minute"
                                    className="w-6 bg-transparent text-center text-sm tabular-nums outline-none"
                                />
                            </div>
                        </div>

                        <div className={cn('mt-3 flex items-center gap-3 border-t pt-3', toneDivider)}>
                            <button
                                type="button"
                                onClick={chooseNow}
                                className="text-xs font-semibold text-accent transition hover:opacity-80"
                            >
                                Now
                            </button>
                            {clearable && (
                                <button
                                    type="button"
                                    onClick={clear}
                                    className={cn('text-xs font-medium transition hover:text-accent', toneMuted)}
                                >
                                    Clear
                                </button>
                            )}
                            <button
                                type="button"
                                onClick={closePanel}
                                className={cn(
                                    'ml-auto inline-flex h-8 items-center rounded-lg px-3 text-xs font-semibold transition',
                                    doneButton,
                                )}
                            >
                                Done
                            </button>
                        </div>
                    </div>,
                    document.body,
                )}
        </div>
    );
}
