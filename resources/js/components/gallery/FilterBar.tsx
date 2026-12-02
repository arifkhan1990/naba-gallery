import { useEffect, useRef, useState } from 'react';
import { router } from '@inertiajs/react';
import {
    ArrowDownUp,
    ChevronDown,
    RectangleHorizontal,
    RectangleVertical,
    Search,
    SlidersHorizontal,
    Square,
    X,
} from 'lucide-react';

import type { Filters, TagChip } from '../../types';
import { activeFilterCount, cn, colorSwatches, filterQuery, orientationLabel, photoSources } from '../../lib/utils';

interface Props {
    filters: Filters;
    tags: TagChip[];
}

const sources = [{ value: '', label: 'All sources' }, ...photoSources];

const orientations = [
    { value: 'landscape', label: 'Landscape', icon: RectangleHorizontal },
    { value: 'portrait', label: 'Portrait', icon: RectangleVertical },
    { value: 'square', label: 'Square', icon: Square },
];

export default function FilterBar({ filters, tags }: Props) {
    const [search, setSearch] = useState(filters.search ?? '');
    const [open, setOpen] = useState(false);
    const searchInput = useRef<HTMLInputElement>(null);
    const sentSearch = useRef(filters.search ?? '');

    useEffect(() => {
        const value = filters.search ?? '';

        if (value !== sentSearch.current) {
            setSearch(value);
            sentSearch.current = value;
        }
    }, [filters.search]);

    useEffect(() => {
        if (search === sentSearch.current) return;

        const timer = window.setTimeout(() => {
            sentSearch.current = search;
            navigate({ search: search || null });
        }, 380);

        return () => window.clearTimeout(timer);
    }, [search]);

    useEffect(() => {
        function onKeyDown(event: KeyboardEvent) {
            if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'k') {
                event.preventDefault();
                searchInput.current?.focus();
            }
        }

        window.addEventListener('keydown', onKeyDown);
        return () => window.removeEventListener('keydown', onKeyDown);
    }, []);

    function navigate(overrides: Partial<Filters>) {
        router.get('/', filterQuery(filters, overrides), {
            preserveState: true,
            preserveScroll: true,
            replace: true,
            onSuccess: () => {
                const archive = document.getElementById('archive');

                if (archive) {
                    window.scrollTo({ top: archive.offsetTop - 128, behavior: 'smooth' });
                }
            },
        });
    }

    const active = activeFilterCount(filters);

    return (
        <section className="sticky top-16 z-40 border-b border-line/70 bg-canvas/90 backdrop-blur-xl">
            <div className="mx-auto w-full max-w-[1600px] px-4 py-3 sm:px-6 lg:px-8">
                <div className="flex items-center gap-2">
                    <div className="relative min-w-0 flex-1">
                        <Search className="pointer-events-none absolute left-3.5 top-1/2 size-4 -translate-y-1/2 text-muted" />
                        <input
                            ref={searchInput}
                            value={search}
                            onChange={(event) => setSearch(event.target.value)}
                            placeholder="Search titles, authors, tags…"
                            className="h-10 w-full rounded-full border border-line bg-surface pl-10 pr-20 text-sm outline-none transition placeholder:text-muted/70 focus:border-ink/25"
                        />
                        {search ? (
                            <button
                                type="button"
                                onClick={() => setSearch('')}
                                className="absolute right-2.5 top-1/2 flex size-6 -translate-y-1/2 items-center justify-center rounded-full text-muted transition hover:bg-panel hover:text-ink"
                                aria-label="Clear search"
                            >
                                <X className="size-3.5" />
                            </button>
                        ) : (
                            <kbd className="pointer-events-none absolute right-3 top-1/2 hidden -translate-y-1/2 items-center gap-0.5 rounded-md border border-line bg-canvas px-1.5 py-0.5 text-[10px] text-muted sm:flex">
                                ⌘K
                            </kbd>
                        )}
                    </div>

                    <div className="relative hidden sm:block">
                        <ArrowDownUp className="pointer-events-none absolute left-3 top-1/2 size-3.5 -translate-y-1/2 text-muted" />
                        <select
                            value={filters.sort ?? 'latest'}
                            onChange={(event) => navigate({ sort: event.target.value })}
                            className="h-10 appearance-none rounded-full border border-line bg-surface pl-9 pr-9 text-sm outline-none transition focus:border-ink/25"
                            aria-label="Sort photographs"
                        >
                            <option value="latest">Latest</option>
                            <option value="popular">Most saved</option>
                        </select>
                        <ChevronDown className="pointer-events-none absolute right-3 top-1/2 size-3.5 -translate-y-1/2 text-muted" />
                    </div>

                    <button
                        type="button"
                        onClick={() => setOpen((current) => !current)}
                        className={cn(
                            'flex h-10 items-center gap-2 rounded-full border px-3.5 text-sm font-medium transition sm:hidden',
                            active > 0
                                ? 'border-accent bg-accent text-accent-ink'
                                : 'border-line bg-surface text-muted',
                        )}
                    >
                        <SlidersHorizontal className="size-4" />
                        Filters
                        {active > 0 && <span className="text-xs">{active}</span>}
                    </button>
                </div>

                <div className={cn('mt-3 gap-4 sm:flex sm:items-center', open ? 'block' : 'hidden sm:flex')}>
                    <div className="no-scrollbar flex items-center gap-1 overflow-x-auto">
                        {sources.map((source) => (
                            <button
                                key={source.value || 'all'}
                                type="button"
                                onClick={() => navigate({ source: source.value || null })}
                                className={cn(
                                    'shrink-0 rounded-full border px-3 py-1.5 text-xs font-medium transition',
                                    (filters.source ?? '') === source.value
                                        ? 'border-ink bg-ink text-canvas'
                                        : 'border-line bg-surface text-muted hover:border-ink/30 hover:text-ink',
                                )}
                            >
                                {source.label}
                            </button>
                        ))}
                    </div>

                    <span className="hidden h-5 w-px bg-line sm:block" />

                    <div className="no-scrollbar mt-3 flex items-center gap-1 overflow-x-auto sm:mt-0">
                        {orientations.map((orientation) => {
                            const Icon = orientation.icon;
                            const selected = filters.orientation === orientation.value;

                            return (
                                <button
                                    key={orientation.value}
                                    type="button"
                                    onClick={() =>
                                        navigate({
                                            orientation: selected ? null : orientation.value,
                                        })
                                    }
                                    aria-label={orientation.label}
                                    title={orientation.label}
                                    className={cn(
                                        'flex size-8 shrink-0 items-center justify-center rounded-full border transition',
                                        selected
                                            ? 'border-ink bg-ink text-canvas'
                                            : 'border-line bg-surface text-muted hover:text-ink',
                                    )}
                                >
                                    <Icon className="size-3.5" />
                                </button>
                            );
                        })}
                    </div>

                    <span className="hidden h-5 w-px bg-line sm:block" />

                    <div className="no-scrollbar mt-3 flex items-center gap-1.5 overflow-x-auto sm:mt-0">
                        <button
                            type="button"
                            onClick={() => navigate({ color: null })}
                            className={cn(
                                'shrink-0 rounded-full border px-2.5 py-1 text-[10px] font-medium transition',
                                !filters.color
                                    ? 'border-ink bg-ink text-canvas'
                                    : 'border-line bg-surface text-muted hover:text-ink',
                            )}
                        >
                            Any
                        </button>
                        {colorSwatches.map((color) => (
                            <button
                                key={color.value}
                                type="button"
                                onClick={() => navigate({ color: filters.color === color.value ? null : color.value })}
                                aria-label={color.label}
                                title={color.label}
                                className={cn(
                                    'size-5 shrink-0 rounded-full border-2 transition',
                                    filters.color === color.value
                                        ? 'scale-110 border-ink'
                                        : 'border-transparent hover:scale-110',
                                )}
                                style={{ backgroundColor: color.css }}
                            />
                        ))}
                    </div>

                    {active > 0 && (
                        <button
                            type="button"
                            onClick={() =>
                                navigate({
                                    search: null,
                                    source: null,
                                    orientation: null,
                                    color: null,
                                    tag: null,
                                })
                            }
                            className="mt-3 flex shrink-0 items-center gap-1 text-xs font-medium text-muted transition hover:text-ink sm:ml-auto sm:mt-0"
                        >
                            <X className="size-3.5" />
                            Clear all
                        </button>
                    )}
                </div>

                {active > 0 && (
                    <div className="mt-3 flex flex-wrap items-center gap-1.5">
                        {filters.search && <FilterChip label={`“${filters.search}”`} onClear={() => setSearch('')} />}
                        {filters.source && (
                            <FilterChip
                                label={
                                    sources.find((source) => source.value === filters.source)?.label ?? filters.source
                                }
                                onClear={() => navigate({ source: null })}
                            />
                        )}
                        {filters.orientation && (
                            <FilterChip
                                label={orientationLabel(filters.orientation)}
                                onClear={() => navigate({ orientation: null })}
                            />
                        )}
                        {filters.color && (
                            <FilterChip
                                label={
                                    colorSwatches.find((color) => color.value === filters.color)?.label ?? filters.color
                                }
                                onClear={() => navigate({ color: null })}
                            />
                        )}
                        {filters.tag && (
                            <FilterChip label={`#${filters.tag}`} onClear={() => navigate({ tag: null })} />
                        )}
                    </div>
                )}

                {tags.length > 0 && (
                    <div className="no-scrollbar mt-3 flex items-center gap-1.5 overflow-x-auto pb-0.5">
                        <span className="shrink-0 pr-1 text-[10px] font-semibold uppercase tracking-[0.18em] text-muted">
                            Tags
                        </span>
                        {tags.map((tag) => (
                            <button
                                key={tag.slug}
                                type="button"
                                onClick={() => navigate({ tag: filters.tag === tag.slug ? null : tag.slug })}
                                className={cn(
                                    'shrink-0 rounded-full border px-2.5 py-1 text-[11px] transition',
                                    filters.tag === tag.slug
                                        ? 'border-accent bg-accent/10 text-accent'
                                        : 'border-transparent bg-panel/60 text-muted hover:bg-panel hover:text-ink',
                                )}
                            >
                                #{tag.name}
                                <span className="ml-1 opacity-50">{tag.photos_count}</span>
                            </button>
                        ))}
                    </div>
                )}
            </div>
        </section>
    );
}

function FilterChip({ label, onClear }: { label: string; onClear: () => void }) {
    return (
        <span className="inline-flex items-center gap-1 rounded-full border border-line bg-surface px-2.5 py-1 text-[11px] text-ink">
            {label}
            <button type="button" onClick={onClear} aria-label={`Clear ${label}`} className="text-muted hover:text-ink">
                <X className="size-3" />
            </button>
        </span>
    );
}
