import { useMemo, useRef, useState } from 'react';
import { Link, useForm, usePage } from '@inertiajs/react';
import {
    ArrowLeft,
    ArrowRight,
    Check,
    Clock3,
    Globe2,
    ImagePlus,
    Loader2,
    MousePointer2,
    RotateCcw,
    Sparkles,
    Truck,
    Wallet,
    ZoomIn,
} from 'lucide-react';

import Layout from '../../components/Layout';
import MockupPreview, { type MockupTransform } from '../../components/merch/MockupPreview';
import type {
    MerchProductCard,
    MerchQuote,
    MerchRegion,
    MoneySettings,
    Photo,
    SharedProps,
    WalletSummary,
} from '../../types';
import { cn, formatMoney, photoAsset } from '../../lib/utils';

interface Props {
    product: MerchProductCard;
    photos: Photo[];
    selected_photo: Photo | null;
    selected_variant_id: number | null;
    quote: MerchQuote | null;
    region: MerchRegion;
    wallet: WalletSummary | null;
    money: MoneySettings;
}

export default function MerchShow({
    product,
    photos,
    selected_photo,
    selected_variant_id,
    quote,
    region,
    wallet,
}: Props) {
    const page = usePage();
    const shared = page.props as unknown as SharedProps;
    const user = shared.auth?.user ?? null;
    const [variantId, setVariantId] = useState(selected_variant_id ?? product.variants[0]?.id ?? 0);
    const [transform, setTransform] = useState<MockupTransform>({
        scale: 1.05,
        offset_x: 0,
        offset_y: 0,
        rotation: 0,
    });
    const drag = useRef<{
        x: number;
        y: number;
        offsetX: number;
        offsetY: number;
        width: number;
        height: number;
    } | null>(null);
    const form = useForm({
        product_id: String(product.id),
        variant_id: String(variantId),
        photo_id: String(selected_photo?.id ?? 0),
        scale: transform.scale,
        offset_x: transform.offset_x,
        offset_y: transform.offset_y,
        rotation: transform.rotation,
        background_hex: '#ffffff',
    });
    const variant = product.variants.find((entry) => entry.id === variantId) ?? product.variants[0];
    const market = product.markets.find((entry) => entry.region === region) ?? product.markets[0];
    const unitPrice = (market?.base_price_cents ?? 0) + (variant?.price_delta_cents ?? 0);
    const shipping = market?.shipping_cents ?? 0;
    const total = unitPrice + shipping;
    const previewUrl = selected_photo ? photoAsset(selected_photo, 'medium') : undefined;
    const printArea = useMemo(
        () => ({
            x: product.print_x,
            y: product.print_y,
            width: product.print_width,
            height: product.print_height,
        }),
        [product],
    );

    function chooseVariant(id: number) {
        setVariantId(id);
        form.setData('variant_id', String(id));
    }

    function updateTransform(next: Partial<MockupTransform>) {
        setTransform((current) => {
            const value = { ...current, ...next };
            form.setData('scale', value.scale);
            form.setData('offset_x', value.offset_x);
            form.setData('offset_y', value.offset_y);
            form.setData('rotation', value.rotation);
            return value;
        });
    }

    function startDrag(event: React.PointerEvent<HTMLDivElement>) {
        event.currentTarget.setPointerCapture(event.pointerId);
        const rect = event.currentTarget.getBoundingClientRect();
        drag.current = {
            x: event.clientX,
            y: event.clientY,
            offsetX: transform.offset_x,
            offsetY: transform.offset_y,
            width: rect.width,
            height: rect.height,
        };
    }

    function moveDrag(event: React.PointerEvent<HTMLDivElement>) {
        if (!drag.current) {
            return;
        }

        const deltaX = ((event.clientX - drag.current.x) / Math.max(drag.current.width, 1)) * 2.4;
        const deltaY = ((event.clientY - drag.current.y) / Math.max(drag.current.height, 1)) * 2.4;

        updateTransform({
            offset_x: Math.max(-1, Math.min(1, drag.current.offsetX + deltaX)),
            offset_y: Math.max(-1, Math.min(1, drag.current.offsetY + deltaY)),
        });
    }

    function endDrag() {
        drag.current = null;
    }

    function submit() {
        form.post('/merch/designs');
    }

    const photoQuery = new URLSearchParams({ region });

    return (
        <Layout wide>
            <div className="mx-auto w-full max-w-[1500px] px-4 py-8 sm:px-6 lg:px-8">
                <div className="flex flex-wrap items-center gap-2 text-xs text-muted">
                    <Link
                        href={`/merch?region=${region}`}
                        className="flex items-center gap-1.5 transition hover:text-ink"
                    >
                        <ArrowLeft className="size-3.5" />
                        Merch studio
                    </Link>
                    <span className="text-line">/</span>
                    <span className="text-ink">{product.name}</span>
                </div>

                <div className="mt-6 grid gap-8 lg:grid-cols-[minmax(0,1fr)_390px]">
                    <section>
                        <div className="relative">
                            <MockupPreview
                                mockup={product.mockup}
                                colorHex={variant?.color_hex ?? '#efe7d7'}
                                photoUrl={previewUrl}
                                photoAlt={selected_photo?.title ?? product.name}
                                mockupImage={
                                    product.mockup_image_path ? `/images/${product.mockup_image_path}` : undefined
                                }
                                print={printArea}
                                transform={transform}
                                className="aspect-square border border-line bg-gradient-to-br from-panel to-surface"
                                interactive
                                onPointerDown={startDrag}
                                onPointerMove={moveDrag}
                                onPointerUp={endDrag}
                            />
                            <div className="pointer-events-none absolute left-4 top-4 inline-flex items-center gap-1.5 rounded-full bg-black/50 px-3 py-1.5 text-[10px] font-semibold text-white backdrop-blur">
                                <MousePointer2 className="size-3" />
                                Drag to position the image
                            </div>
                        </div>

                        <div className="mt-3 flex flex-wrap items-center justify-between gap-3 rounded-2xl border border-line bg-surface px-4 py-3">
                            <div className="flex items-center gap-2 text-xs text-muted">
                                <ZoomIn className="size-4" />
                                <span className="font-semibold text-ink">{Math.round(transform.scale * 100)}%</span>
                            </div>
                            <input
                                type="range"
                                min="1"
                                max="2.5"
                                step="0.01"
                                value={transform.scale}
                                onChange={(event) => updateTransform({ scale: Number(event.target.value) })}
                                className="h-1.5 w-full max-w-xs accent-[#f2b34b]"
                                aria-label="Zoom"
                            />
                            <button
                                type="button"
                                onClick={() => updateTransform({ scale: 1.05, offset_x: 0, offset_y: 0, rotation: 0 })}
                                className="inline-flex items-center gap-1.5 rounded-full border border-line px-3 py-1.5 text-[11px] font-semibold text-muted transition hover:text-ink"
                            >
                                <RotateCcw className="size-3.5" />
                                Reset
                            </button>
                        </div>
                    </section>

                    <aside className="lg:sticky lg:top-24 lg:self-start">
                        <div className="rounded-3xl border border-line bg-surface p-5">
                            <div className="flex items-start justify-between gap-3">
                                <div>
                                    <p className="text-[10px] font-semibold uppercase tracking-[0.18em] text-muted">
                                        {product.category} · {product.mockup}
                                    </p>
                                    <h1 className="mt-1 font-display text-4xl tracking-tight">{product.name}</h1>
                                </div>
                                <div className="rounded-2xl bg-panel px-3 py-2 text-right">
                                    <p className="text-[9px] uppercase tracking-[0.14em] text-muted">Total</p>
                                    <p className="mt-0.5 text-sm font-semibold">
                                        {formatMoney(total, market?.currency)}
                                    </p>
                                </div>
                            </div>
                            <p className="mt-3 text-sm leading-relaxed text-muted">
                                {product.description ?? product.tagline}
                            </p>

                            {!selected_photo && (
                                <div className="mt-6 rounded-2xl border border-dashed border-accent/40 bg-accent/5 p-4">
                                    <div className="flex items-center gap-2 text-xs font-semibold text-ink">
                                        <ImagePlus className="size-4 text-accent" />
                                        Pick a photograph to begin
                                    </div>
                                    <p className="mt-1 text-[11px] leading-relaxed text-muted">
                                        Only works whose rights holder has enabled merchandise appear here.
                                    </p>
                                </div>
                            )}

                            {selected_photo && (
                                <div className="mt-5 flex items-center gap-3 rounded-2xl border border-line bg-panel/60 p-3">
                                    <img
                                        src={photoAsset(selected_photo, 'thumb')}
                                        alt={selected_photo.title}
                                        className="size-14 rounded-xl object-cover"
                                    />
                                    <div className="min-w-0 flex-1">
                                        <p className="truncate text-sm font-semibold">{selected_photo.title}</p>
                                        <p className="truncate text-[11px] text-muted">
                                            {selected_photo.author} · {selected_photo.merch_royalty_percent ?? 15}%
                                            artist royalty
                                        </p>
                                    </div>
                                    <Link
                                        href={`/merch/${product.slug}?region=${region}`}
                                        className="text-[11px] font-semibold text-accent"
                                    >
                                        Change
                                    </Link>
                                </div>
                            )}

                            <div className="mt-6">
                                <div className="flex items-center justify-between">
                                    <p className="text-xs font-semibold">Colour</p>
                                    <span className="text-[11px] text-muted">{variant?.color_name}</span>
                                </div>
                                <div className="mt-2 flex flex-wrap gap-2">
                                    {[
                                        ...new Map(product.variants.map((entry) => [entry.color_hex, entry])).values(),
                                    ].map((entry) => (
                                        <button
                                            key={entry.color_hex}
                                            type="button"
                                            onClick={() => {
                                                const match = product.variants.find(
                                                    (candidate) =>
                                                        candidate.color_hex === entry.color_hex &&
                                                        (candidate.size === variant?.size || !variant?.size),
                                                );
                                                chooseVariant(match?.id ?? entry.id);
                                            }}
                                            className={cn(
                                                'flex items-center gap-2 rounded-full border px-2.5 py-1.5 text-[11px] font-semibold transition',
                                                variant?.color_hex === entry.color_hex
                                                    ? 'border-ink bg-panel'
                                                    : 'border-line text-muted hover:border-ink/30',
                                            )}
                                        >
                                            <span
                                                className="size-4 rounded-full border border-black/10"
                                                style={{ backgroundColor: entry.color_hex }}
                                            />
                                            {entry.color_name}
                                        </button>
                                    ))}
                                </div>
                            </div>

                            {product.variants.some((entry) => entry.size) && (
                                <div className="mt-5">
                                    <p className="text-xs font-semibold">Size</p>
                                    <div className="mt-2 flex flex-wrap gap-2">
                                        {[...new Set(product.variants.map((entry) => entry.size).filter(Boolean))].map(
                                            (size) => {
                                                const match =
                                                    product.variants.find(
                                                        (entry) =>
                                                            entry.size === size &&
                                                            entry.color_hex === variant?.color_hex,
                                                    ) ?? product.variants.find((entry) => entry.size === size);

                                                return (
                                                    <button
                                                        key={size}
                                                        type="button"
                                                        onClick={() => match && chooseVariant(match.id)}
                                                        className={cn(
                                                            'min-w-10 rounded-full border px-3 py-1.5 text-[11px] font-semibold transition',
                                                            variant?.size === size
                                                                ? 'border-ink bg-ink text-canvas'
                                                                : 'border-line text-muted hover:border-ink/30',
                                                        )}
                                                    >
                                                        {size}
                                                    </button>
                                                );
                                            },
                                        )}
                                    </div>
                                </div>
                            )}

                            <div className="mt-5 flex items-center gap-2">
                                <span className="text-[11px] font-semibold text-muted">Market</span>
                                <div className="ml-auto inline-flex rounded-full border border-line bg-panel p-0.5 text-[10px] font-semibold">
                                    <Link
                                        href={`/merch/${product.slug}?region=bd${selected_photo ? `&photo=${selected_photo.slug}` : ''}`}
                                        className={cn(
                                            'rounded-full px-3 py-1.5',
                                            region === 'bd' ? 'bg-ink text-canvas' : 'text-muted',
                                        )}
                                    >
                                        BD
                                    </Link>
                                    <Link
                                        href={`/merch/${product.slug}?region=global${selected_photo ? `&photo=${selected_photo.slug}` : ''}`}
                                        className={cn(
                                            'rounded-full px-3 py-1.5',
                                            region === 'global' ? 'bg-ink text-canvas' : 'text-muted',
                                        )}
                                    >
                                        Global
                                    </Link>
                                </div>
                            </div>

                            <div className="mt-5 space-y-1.5 border-t border-line pt-4 text-xs">
                                <Row label="Print" value={formatMoney(unitPrice, market?.currency)} />
                                <Row label="Shipping" value={formatMoney(shipping, market?.currency)} />
                                <Row
                                    label="Delivery"
                                    value={`${market?.estimated_days_min ?? 3}–${market?.estimated_days_max ?? 7} days`}
                                />
                                <div className="flex items-center justify-between pt-2 text-sm font-semibold">
                                    <span>Total</span>
                                    <span>{formatMoney(total, market?.currency)}</span>
                                </div>
                            </div>

                            {user ? (
                                <button
                                    type="button"
                                    onClick={submit}
                                    disabled={!selected_photo || form.processing || !variant}
                                    className="mt-5 inline-flex h-11 w-full items-center justify-center gap-2 rounded-full bg-ink text-sm font-semibold text-canvas transition hover:bg-accent hover:text-accent-ink disabled:cursor-not-allowed disabled:opacity-40"
                                >
                                    {form.processing ? (
                                        <Loader2 className="size-4 animate-spin" />
                                    ) : (
                                        <Sparkles className="size-4" />
                                    )}
                                    Continue to checkout
                                    <ArrowRight className="size-4" />
                                </button>
                            ) : (
                                <Link
                                    href="/login"
                                    className="mt-5 inline-flex h-11 w-full items-center justify-center gap-2 rounded-full bg-ink text-sm font-semibold text-canvas transition hover:bg-accent hover:text-accent-ink"
                                >
                                    Sign in to continue
                                    <ArrowRight className="size-4" />
                                </Link>
                            )}

                            <div className="mt-3 flex items-center justify-between text-[11px] text-muted">
                                <span className="inline-flex items-center gap-1.5">
                                    <Wallet className="size-3.5" />
                                    {wallet ? formatMoney(wallet.available_cents, wallet.currency) : 'Wallet checkout'}
                                </span>
                                <a href="/studio/wallet" className="font-semibold text-accent">
                                    Top up
                                </a>
                            </div>

                            {form.errors.photo_id && (
                                <p className="mt-2 text-[11px] font-medium text-red-500">{form.errors.photo_id}</p>
                            )}
                            {form.errors.product_id && (
                                <p className="mt-2 text-[11px] font-medium text-red-500">{form.errors.product_id}</p>
                            )}
                        </div>

                        <div className="mt-4 grid grid-cols-3 gap-2 text-center text-[10px] text-muted">
                            <Badge icon={Truck} label="Tracked delivery" />
                            <Badge icon={Globe2} label="Local & global" />
                            <Badge icon={Clock3} label="Made on demand" />
                        </div>
                    </aside>
                </div>

                <section className="mt-12">
                    <div className="flex flex-wrap items-end justify-between gap-3">
                        <div>
                            <p className="text-[10px] font-semibold uppercase tracking-[0.2em] text-muted">
                                {selected_photo ? 'Try another work' : 'Choose a photograph'}
                            </p>
                            <h2 className="mt-1 font-display text-3xl tracking-tight">From the archive</h2>
                        </div>
                        <Link
                            href={`/merch?region=${region}`}
                            className="text-xs font-semibold text-accent hover:underline"
                        >
                            All products
                        </Link>
                    </div>

                    <div className="mt-4 grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-6">
                        {photos.map((photo) => {
                            const query = new URLSearchParams({
                                ...Object.fromEntries(photoQuery),
                                photo: photo.slug,
                                variant: String(variantId),
                            });
                            const active = selected_photo?.id === photo.id;

                            return (
                                <Link
                                    key={photo.id}
                                    href={`/merch/${product.slug}?${query.toString()}`}
                                    className={cn(
                                        'group overflow-hidden rounded-2xl border bg-surface transition',
                                        active
                                            ? 'border-accent ring-2 ring-accent/30'
                                            : 'border-line hover:border-ink/30',
                                    )}
                                >
                                    <div className="relative aspect-square overflow-hidden">
                                        <img
                                            src={photoAsset(photo, 'thumb')}
                                            alt={photo.title}
                                            className="h-full w-full object-cover transition duration-500 group-hover:scale-105"
                                            loading="lazy"
                                        />
                                        {active && (
                                            <span className="absolute right-2 top-2 flex size-6 items-center justify-center rounded-full bg-accent text-accent-ink">
                                                <Check className="size-3.5" />
                                            </span>
                                        )}
                                    </div>
                                    <div className="p-2">
                                        <p className="truncate text-[11px] font-semibold">{photo.title}</p>
                                        <p className="truncate text-[10px] text-muted">{photo.author}</p>
                                    </div>
                                </Link>
                            );
                        })}
                    </div>

                    {photos.length === 0 && (
                        <div className="mt-4 rounded-2xl border border-dashed border-line p-10 text-center text-sm text-muted">
                            No work has been licensed for merchandise yet.
                        </div>
                    )}
                </section>
            </div>

            {quote && (
                <div className="mx-auto mt-4 w-full max-w-[1500px] px-4 pb-10 text-[11px] text-muted sm:px-6 lg:px-8">
                    Server-side quote: {formatMoney(quote.total_cents, quote.currency)} including{' '}
                    {quote.royalty_percent}% royalty and delivery to{' '}
                    {region === 'bd' ? 'Bangladesh' : 'an international address'}.
                </div>
            )}
        </Layout>
    );
}

function Row({ label, value }: { label: string; value: string }) {
    return (
        <div className="flex items-center justify-between text-muted">
            <span>{label}</span>
            <span className="font-medium text-ink">{value}</span>
        </div>
    );
}

function Badge({ icon: Icon, label }: { icon: typeof Truck; label: string }) {
    return (
        <div className="rounded-xl border border-line bg-surface px-2 py-3">
            <Icon className="mx-auto size-4 text-accent" />
            <p className="mt-1.5 leading-tight">{label}</p>
        </div>
    );
}
