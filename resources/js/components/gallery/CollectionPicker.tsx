import { useEffect, useRef, useState } from 'react';
import { router, usePage } from '@inertiajs/react';
import { BookmarkPlus, Loader2, Plus } from 'lucide-react';

import type { SharedProps } from '../../types';
import { cn } from '../../lib/utils';

interface Props {
    photoId: number;
    className?: string;
    label?: boolean;
    tone?: 'overlay' | 'surface';
    placement?: 'top' | 'bottom';
}

export default function CollectionPicker({
    photoId,
    className,
    label = false,
    tone = 'overlay',
    placement = 'top',
}: Props) {
    const page = usePage();
    const props = page.props as unknown as SharedProps;
    const collections = props.collections ?? [];
    const [open, setOpen] = useState(false);
    const [name, setName] = useState('');
    const [busy, setBusy] = useState(false);
    const panel = useRef<HTMLDivElement>(null);

    useEffect(() => {
        if (!open) return;

        function onPointerDown(event: MouseEvent) {
            if (panel.current && !panel.current.contains(event.target as Node)) {
                setOpen(false);
            }
        }

        document.addEventListener('mousedown', onPointerDown);
        return () => document.removeEventListener('mousedown', onPointerDown);
    }, [open]);

    function addTo(slug: string) {
        if (busy) return;
        setBusy(true);
        router.post(
            `/collections/${slug}/photos`,
            { photo_id: photoId },
            {
                preserveScroll: true,
                preserveState: true,
                only: ['collections'],
                onSuccess: () => setOpen(false),
                onFinish: () => setBusy(false),
            },
        );
    }

    function create(event: React.FormEvent) {
        event.preventDefault();

        if (busy || name.trim().length < 2) return;

        setBusy(true);
        router.post(
            '/collections',
            { name: name.trim(), photo_id: photoId },
            {
                preserveScroll: true,
                preserveState: true,
                only: ['collections'],
                onSuccess: () => {
                    setName('');
                    setOpen(false);
                },
                onFinish: () => setBusy(false),
            },
        );
    }

    return (
        <div className="relative" ref={panel}>
            <button
                type="button"
                onClick={() => setOpen((current) => !current)}
                className={cn(
                    'inline-flex h-9 items-center justify-center gap-2 rounded-full border px-3.5 text-xs font-semibold backdrop-blur-md transition',
                    label ? undefined : 'w-9 px-0',
                    tone === 'surface'
                        ? 'border-line bg-surface text-ink hover:bg-panel'
                        : 'border-white/20 bg-black/30 text-white hover:bg-black/55',
                    className,
                )}
                aria-label="Save to collection"
                aria-expanded={open}
                title="Save to collection"
            >
                <BookmarkPlus className="size-4" />
                {label && <span>Collect</span>}
            </button>

            {open && (
                <div
                    className={cn(
                        'animate-fade-up absolute right-0 z-30 w-72 overflow-hidden rounded-2xl border border-line bg-surface p-2 text-ink shadow-2xl',
                        tone === 'overlay' && 'dark',
                        placement === 'bottom' ? 'top-full mt-2' : 'bottom-full mb-2',
                    )}
                >
                    <p className="px-2 pb-2 pt-1 text-[10px] font-semibold uppercase tracking-[0.18em] text-muted">
                        Save to collection
                    </p>

                    <div className="no-scrollbar max-h-56 overflow-y-auto">
                        {collections.length === 0 && (
                            <p className="px-2 py-3 text-xs leading-relaxed text-muted">
                                No collections yet. Create one below.
                            </p>
                        )}
                        {collections.map((collection) => (
                            <button
                                key={collection.id}
                                type="button"
                                onClick={() => addTo(collection.slug)}
                                disabled={busy}
                                className="flex w-full items-center justify-between gap-3 rounded-xl px-2.5 py-2 text-left text-sm transition hover:bg-panel disabled:opacity-60"
                            >
                                <span className="line-clamp-1">{collection.name}</span>
                                <span className="shrink-0 text-[10px] text-muted">{collection.photos_count}</span>
                            </button>
                        ))}
                    </div>

                    <form onSubmit={create} className="mt-2 border-t border-line pt-2">
                        <div className="flex items-center gap-1.5">
                            <input
                                value={name}
                                onChange={(event) => setName(event.target.value)}
                                placeholder="New collection"
                                maxLength={80}
                                className="h-9 min-w-0 flex-1 rounded-xl border border-line bg-canvas px-3 text-xs outline-none transition placeholder:text-muted/70 focus:border-accent"
                            />
                            <button
                                type="submit"
                                disabled={busy || name.trim().length < 2}
                                className="flex size-9 shrink-0 items-center justify-center rounded-xl bg-accent text-accent-ink transition disabled:opacity-40"
                                aria-label="Create collection"
                            >
                                {busy ? <Loader2 className="size-4 animate-spin" /> : <Plus className="size-4" />}
                            </button>
                        </div>
                    </form>
                </div>
            )}
        </div>
    );
}
