import { Link } from '@inertiajs/react';
import { useForm } from '@inertiajs/react';
import { ArrowRight, BadgeDollarSign, Check, ImageOff, Loader2, Palette, ShieldCheck } from 'lucide-react';

import Layout from '../../components/Layout';
import type { MoneySettings, Paginator, Photo } from '../../types';
import { formatMoney, photoAsset } from '../../lib/utils';

interface Stats {
    photos: number;
    enabled: number;
    pending_cents: number;
    credited_cents: number;
    currency: string;
}

interface Props {
    photos: Paginator<Photo>;
    stats: Stats;
    money: MoneySettings;
}

export default function StudioMerch({ photos, stats }: Props) {
    return (
        <Layout>
            <div className="mx-auto w-full max-w-6xl px-4 py-10 sm:px-6 lg:py-14">
                <div className="flex flex-wrap items-end justify-between gap-4">
                    <div>
                        <Link href="/studio" className="text-[11px] font-semibold text-muted hover:text-ink">
                            ← Studio
                        </Link>
                        <div className="mt-3 flex items-center gap-2 text-[10px] font-semibold uppercase tracking-[0.2em] text-muted">
                            <Palette className="size-3.5 text-accent" />
                            Merchandise licensing
                        </div>
                        <h1 className="mt-2 font-display text-5xl tracking-tight">Put your work on things</h1>
                        <p className="mt-2 max-w-2xl text-sm leading-relaxed text-muted">
                            Choose which photographs may be printed on merchandise. You keep ownership, credit, and a
                            royalty on every sale — the licence follows the work if ownership changes.
                        </p>
                    </div>
                    <Link
                        href="/merch"
                        className="inline-flex h-10 items-center gap-2 rounded-full bg-ink px-5 text-sm font-semibold text-canvas transition hover:bg-accent hover:text-accent-ink"
                    >
                        Open merch studio
                        <ArrowRight className="size-4" />
                    </Link>
                </div>

                <div className="mt-7 grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
                    <Stat icon={ShieldCheck} label="Owned works" value={String(stats.photos)} />
                    <Stat icon={Check} label="Licensed" value={String(stats.enabled)} />
                    <Stat
                        icon={BadgeDollarSign}
                        label="Royalties pending"
                        value={formatMoney(stats.pending_cents, stats.currency)}
                    />
                    <Stat
                        icon={BadgeDollarSign}
                        label="Royalties paid"
                        value={formatMoney(stats.credited_cents, stats.currency)}
                    />
                </div>

                <div className="mt-8 grid gap-4 md:grid-cols-2">
                    {photos.data.map((photo) => (
                        <LicenceCard key={photo.id} photo={photo} currency={stats.currency} />
                    ))}
                </div>

                {photos.data.length === 0 && (
                    <div className="mt-8 rounded-3xl border border-dashed border-line px-6 py-20 text-center">
                        <ImageOff className="mx-auto size-8 text-muted/40" />
                        <h2 className="mt-4 font-display text-3xl tracking-tight">No photographs yet</h2>
                        <p className="mx-auto mt-2 max-w-sm text-sm text-muted">
                            Upload a photograph you own, or win one at auction, to licence it for merchandise.
                        </p>
                        <Link
                            href="/studio/photos"
                            className="mt-5 inline-flex h-10 items-center gap-2 rounded-full bg-ink px-5 text-sm font-semibold text-canvas"
                        >
                            Upload a photograph
                        </Link>
                    </div>
                )}

                {photos.last_page > 1 && (
                    <div className="mt-6 flex items-center justify-center gap-2">
                        {photos.links.map((link, index) =>
                            link.url ? (
                                <Link
                                    key={index}
                                    href={link.url}
                                    className={`flex size-8 items-center justify-center rounded-full border text-xs font-semibold ${
                                        link.active ? 'border-ink bg-ink text-canvas' : 'border-line text-muted'
                                    }`}
                                    dangerouslySetInnerHTML={{ __html: link.label }}
                                />
                            ) : (
                                <span
                                    key={index}
                                    className="flex size-8 items-center justify-center rounded-full border border-line/50 text-xs text-muted/40"
                                    dangerouslySetInnerHTML={{ __html: link.label }}
                                />
                            ),
                        )}
                    </div>
                )}
            </div>
        </Layout>
    );
}

function LicenceCard({ photo, currency }: { photo: Photo; currency: string }) {
    const form = useForm({
        enabled: Boolean(photo.merch_enabled),
        royalty_percent: String(photo.merch_royalty_percent ?? 15),
        note: photo.merch_note ?? '',
    });

    function save() {
        form.patch(`/studio/merch/${photo.slug}`, { preserveScroll: true });
    }

    return (
        <article className="overflow-hidden rounded-3xl border border-line bg-surface">
            <div className="flex gap-4 p-4">
                <div className="size-28 shrink-0 overflow-hidden rounded-2xl bg-panel">
                    <img src={photoAsset(photo, 'thumb')} alt={photo.title} className="h-full w-full object-cover" />
                </div>
                <div className="min-w-0 flex-1">
                    <p className="text-[10px] font-semibold uppercase tracking-[0.16em] text-muted">{photo.license}</p>
                    <h2 className="mt-1 truncate font-display text-2xl tracking-tight">{photo.title}</h2>
                    <p className="mt-1 text-[11px] text-muted">
                        {photo.width} × {photo.height} · {photo.author}
                    </p>
                    <div className="mt-3 flex items-center gap-2">
                        <button
                            type="button"
                            role="switch"
                            aria-checked={form.data.enabled}
                            onClick={() => form.setData('enabled', !form.data.enabled)}
                            className={`relative h-6 w-11 rounded-full transition ${
                                form.data.enabled ? 'bg-emerald-500' : 'bg-line'
                            }`}
                        >
                            <span
                                className={`absolute top-0.5 size-5 rounded-full bg-white shadow transition ${
                                    form.data.enabled ? 'left-[22px]' : 'left-0.5'
                                }`}
                            />
                        </button>
                        <span className="text-[11px] font-semibold">
                            {form.data.enabled ? 'Merchandise enabled' : 'Not available for products'}
                        </span>
                    </div>
                </div>
            </div>

            <div className="grid gap-3 border-t border-line bg-panel/40 p-4 sm:grid-cols-[110px_1fr]">
                <label className="block">
                    <span className="text-[10px] font-semibold uppercase tracking-[0.14em] text-muted">Royalty</span>
                    <div className="mt-1.5 flex items-center gap-1">
                        <input
                            type="number"
                            min={0}
                            max={60}
                            value={form.data.royalty_percent}
                            onChange={(event) => form.setData('royalty_percent', event.target.value)}
                            className="field h-9 w-16 px-2 py-1 text-xs"
                        />
                        <span className="text-xs font-semibold">%</span>
                    </div>
                </label>
                <label className="block">
                    <span className="text-[10px] font-semibold uppercase tracking-[0.14em] text-muted">
                        Licensing note (optional)
                    </span>
                    <input
                        value={form.data.note}
                        onChange={(event) => form.setData('note', event.target.value)}
                        className="field mt-1.5 h-9 py-1 text-xs"
                        placeholder="e.g. Available for apparel only"
                    />
                </label>
            </div>

            {Object.values(form.errors).length > 0 && (
                <p className="border-t border-line px-4 py-2 text-[11px] font-medium text-red-500">
                    {Object.values(form.errors)[0]}
                </p>
            )}

            <div className="flex items-center justify-between border-t border-line px-4 py-3">
                <p className="text-[11px] text-muted">
                    You earn {form.data.royalty_percent || 0}% of the product price
                    <span className="text-muted/70"> · {currency}</span>
                </p>
                <button
                    type="button"
                    onClick={save}
                    disabled={form.processing}
                    className="inline-flex h-8 items-center gap-1.5 rounded-full bg-ink px-3.5 text-[11px] font-semibold text-canvas transition hover:bg-accent hover:text-accent-ink disabled:opacity-50"
                >
                    {form.processing ? <Loader2 className="size-3.5 animate-spin" /> : <Check className="size-3.5" />}
                    Save
                </button>
            </div>
        </article>
    );
}

function Stat({ icon: Icon, label, value }: { icon: typeof Check; label: string; value: string }) {
    return (
        <div className="rounded-2xl border border-line bg-surface px-4 py-3">
            <div className="flex items-center gap-1.5 text-[10px] font-semibold uppercase tracking-[0.14em] text-muted">
                <Icon className="size-3.5 text-accent" />
                {label}
            </div>
            <p className="mt-2 text-lg font-semibold">{value}</p>
        </div>
    );
}
