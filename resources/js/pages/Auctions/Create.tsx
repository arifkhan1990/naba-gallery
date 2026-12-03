import { useMemo, useState } from 'react';
import { Link, useForm } from '@inertiajs/react';
import { ArrowLeft, Gavel, Loader2, ShieldCheck } from 'lucide-react';

import Layout from '../../components/Layout';
import DateTimePicker from '../../components/ui/DateTimePicker';
import Select from '../../components/ui/Select';
import type { Exhibition, MoneySettings, Photo } from '../../types';
import { cn, formatMoneyBoth, localInputToIso, photoAsset } from '../../lib/utils';

interface Props {
    photos: Photo[];
    exhibitions: Exhibition[];
    draft: { photo_id: number | null; exhibition_id: number | null };
    money: MoneySettings;
}

export default function AuctionCreate({ photos, exhibitions, draft, money }: Props) {
    const initialPhoto = useMemo(() => draft.photo_id ?? photos[0]?.id ?? 0, [draft.photo_id, photos]);
    const [selected, setSelected] = useState(initialPhoto);
    const form = useForm({
        photo_id: String(initialPhoto),
        exhibition_id: draft.exhibition_id ? String(draft.exhibition_id) : '',
        starting_bid: '100',
        reserve_price: '',
        min_increment: '10',
        buyout_price: '',
        duration_hours: '24',
        starts_at: '',
    });

    const photo = photos.find((entry) => entry.id === Number(selected));

    function submit(event: React.FormEvent) {
        event.preventDefault();
        form.transform((data) => ({
            ...data,
            starts_at: localInputToIso(data.starts_at),
        }));
        form.post('/auctions');
    }

    if (photos.length === 0) {
        return (
            <Layout>
                <div className="mx-auto w-full max-w-2xl px-4 py-24 text-center sm:px-6">
                    <Gavel className="mx-auto size-10 text-muted/30" />
                    <h1 className="mt-5 font-display text-4xl">No photographs to auction</h1>
                    <p className="mx-auto mt-2 max-w-md text-sm text-muted">
                        Upload a photograph you own, or win one at auction, before listing a sale.
                    </p>
                    <Link
                        href="/studio/photos"
                        className="mt-6 inline-flex h-10 items-center rounded-full bg-ink px-5 text-sm font-semibold text-canvas"
                    >
                        Upload a photograph
                    </Link>
                </div>
            </Layout>
        );
    }

    return (
        <Layout>
            <div className="mx-auto w-full max-w-5xl px-4 py-10 sm:px-6 lg:py-14">
                <Link
                    href="/studio"
                    className="inline-flex items-center gap-1.5 text-xs text-muted transition hover:text-ink"
                >
                    <ArrowLeft className="size-3.5" />
                    Back to studio
                </Link>

                <div className="mt-5">
                    <div className="flex items-center gap-2 text-[10px] font-semibold uppercase tracking-[0.2em] text-muted">
                        <Gavel className="size-3.5 text-accent" />
                        Timed ownership auction
                    </div>
                    <h1 className="mt-3 font-display text-5xl tracking-tight">List a photograph</h1>
                    <p className="mt-3 max-w-2xl text-sm leading-relaxed text-muted">
                        Bidders hold funds in escrow. When the clock stops, the highest bid wins ownership and the
                        seller is paid the final price minus the {money.platform_fee_percent}% platform fee. The author
                        credit never changes.
                    </p>
                </div>

                <form onSubmit={submit} className="mt-8 grid gap-6 lg:grid-cols-[1.1fr_1fr]">
                    <div>
                        <p className="text-xs font-semibold text-muted">Choose a photograph you own</p>
                        <div className="mt-2 grid max-h-[520px] grid-cols-2 gap-2 overflow-y-auto pr-1 sm:grid-cols-3">
                            {photos.map((entry) => (
                                <button
                                    key={entry.id}
                                    type="button"
                                    onClick={() => {
                                        setSelected(entry.id);
                                        form.setData('photo_id', String(entry.id));
                                    }}
                                    className={cn(
                                        'overflow-hidden rounded-xl border text-left transition',
                                        selected === entry.id
                                            ? 'border-accent ring-2 ring-accent/30'
                                            : 'border-line hover:border-ink/30',
                                    )}
                                >
                                    <img
                                        src={photoAsset(entry, 'thumb')}
                                        alt={entry.title}
                                        className="aspect-square w-full object-cover"
                                    />
                                    <span className="block truncate px-2 py-1.5 text-[11px] font-medium">
                                        {entry.title}
                                    </span>
                                </button>
                            ))}
                        </div>
                        {form.errors.photo_id && <p className="mt-2 text-xs text-red-500">{form.errors.photo_id}</p>}
                    </div>

                    <div className="space-y-4">
                        {photo && (
                            <div className="flex items-center gap-3 rounded-2xl border border-line bg-surface p-3">
                                <img
                                    src={photoAsset(photo, 'thumb')}
                                    alt=""
                                    className="size-14 rounded-xl object-cover"
                                />
                                <div className="min-w-0">
                                    <p className="truncate text-sm font-semibold">{photo.title}</p>
                                    <p className="text-[11px] text-muted">
                                        {photo.width} × {photo.height} · author {photo.author}
                                    </p>
                                </div>
                            </div>
                        )}

                        <Field label="Exhibition room (optional)" error={form.errors.exhibition_id}>
                            <Select
                                value={form.data.exhibition_id}
                                onChange={(value) => form.setData('exhibition_id', value)}
                                options={[
                                    { value: '', label: 'Standalone auction' },
                                    ...exhibitions.map((exhibition) => ({
                                        value: String(exhibition.id),
                                        label: exhibition.title,
                                    })),
                                ]}
                                placeholder="Standalone auction"
                                ariaLabel="Exhibition room"
                                className="h-10 w-full rounded-xl border border-line bg-surface px-3 text-sm outline-none focus-visible:border-accent"
                            />
                        </Field>

                        <div className="grid grid-cols-2 gap-3">
                            <Field label="Starting bid (BDT)" error={form.errors.starting_bid}>
                                <input
                                    value={form.data.starting_bid}
                                    onChange={(event) => form.setData('starting_bid', event.target.value)}
                                    inputMode="numeric"
                                    className="h-10 w-full rounded-xl border border-line bg-surface px-3 text-sm outline-none focus:border-accent"
                                />
                            </Field>
                            <Field label="Minimum increment (BDT)" error={form.errors.min_increment}>
                                <input
                                    value={form.data.min_increment}
                                    onChange={(event) => form.setData('min_increment', event.target.value)}
                                    inputMode="numeric"
                                    className="h-10 w-full rounded-xl border border-line bg-surface px-3 text-sm outline-none focus:border-accent"
                                />
                            </Field>
                            <Field label="Reserve (optional, BDT)" error={form.errors.reserve_price}>
                                <input
                                    value={form.data.reserve_price}
                                    onChange={(event) => form.setData('reserve_price', event.target.value)}
                                    inputMode="numeric"
                                    placeholder="No reserve"
                                    className="h-10 w-full rounded-xl border border-line bg-surface px-3 text-sm outline-none focus:border-accent"
                                />
                            </Field>
                            <Field label="Buyout (optional, BDT)" error={form.errors.buyout_price}>
                                <input
                                    value={form.data.buyout_price}
                                    onChange={(event) => form.setData('buyout_price', event.target.value)}
                                    inputMode="numeric"
                                    placeholder="No buyout"
                                    className="h-10 w-full rounded-xl border border-line bg-surface px-3 text-sm outline-none focus:border-accent"
                                />
                            </Field>
                            <Field label="Duration (hours)" error={form.errors.duration_hours}>
                                <input
                                    value={form.data.duration_hours}
                                    onChange={(event) => form.setData('duration_hours', event.target.value)}
                                    inputMode="numeric"
                                    className="h-10 w-full rounded-xl border border-line bg-surface px-3 text-sm outline-none focus:border-accent"
                                />
                            </Field>
                            <Field label="Start (optional)" error={form.errors.starts_at}>
                                <DateTimePicker
                                    value={form.data.starts_at}
                                    onChange={(value) => form.setData('starts_at', value)}
                                    placeholder="Starts immediately"
                                    ariaLabel="Auction start"
                                    className="h-10 w-full rounded-xl border border-line bg-surface px-3 text-sm outline-none focus-visible:border-accent"
                                />
                            </Field>
                        </div>

                        <div className="rounded-2xl border border-line bg-panel/50 p-4 text-xs leading-relaxed text-muted">
                            <p className="flex items-center gap-1.5 font-semibold text-ink">
                                <ShieldCheck className="size-3.5 text-accent" />
                                Settlement preview
                            </p>
                            <p className="mt-1.5">
                                A {formatMoneyBoth(
                                    Number(form.data.starting_bid || 0) * 100,
                                    'BDT',
                                    money.usd_rate,
                                )}{' '}
                                winning bid would pay the seller{' '}
                                {formatMoneyBoth(
                                    Math.round(
                                        Number(form.data.starting_bid || 0) *
                                            100 *
                                            (1 - money.platform_fee_percent / 100),
                                    ),
                                    'BDT',
                                    money.usd_rate,
                                )}{' '}
                                after the platform fee.
                            </p>
                            <p className="mt-1.5">
                                Late bids in the final two minutes extend the clock by two minutes to prevent sniping.
                            </p>
                        </div>

                        <button
                            type="submit"
                            disabled={form.processing}
                            className="inline-flex h-11 w-full items-center justify-center gap-2 rounded-xl bg-ink px-5 text-sm font-semibold text-canvas transition hover:bg-accent hover:text-accent-ink disabled:opacity-50"
                        >
                            {form.processing ? (
                                <Loader2 className="size-4 animate-spin" />
                            ) : (
                                <Gavel className="size-4" />
                            )}
                            Start auction
                        </button>
                    </div>
                </form>
            </div>
        </Layout>
    );
}

function Field({ label, error, children }: { label: string; error?: string; children: React.ReactNode }) {
    return (
        <div>
            <label className="text-[11px] font-semibold text-muted">{label}</label>
            <div className="mt-1">{children}</div>
            {error && <p className="mt-1 text-xs text-red-500">{error}</p>}
        </div>
    );
}
