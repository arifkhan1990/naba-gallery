import { useMemo, useState } from 'react';
import { Link, useForm } from '@inertiajs/react';
import { ArrowLeft, Check, Loader2, ShieldCheck, Truck, Wallet } from 'lucide-react';

import Layout from '../../components/Layout';
import MockupPreview from '../../components/merch/MockupPreview';
import type {
    MerchDesign,
    AdminMerchProduct,
    MerchQuote,
    MerchRegion,
    MerchVariant,
    MoneySettings,
    Photo,
    WalletSummary,
} from '../../types';
import { cn, formatMoney, photoAsset } from '../../lib/utils';

interface Props {
    design: MerchDesign;
    photo: Photo;
    product: AdminMerchProduct;
    variant: MerchVariant;
    quote: MerchQuote;
    wallet: WalletSummary;
    region: MerchRegion;
    money: MoneySettings;
}

export default function MerchCheckout({ design, photo, product, variant, quote, wallet, region, money }: Props) {
    const [quantity, setQuantity] = useState(1);
    const form = useForm({
        region,
        payment_method: 'wallet',
        quantity: '1',
        contact_name: '',
        contact_phone: '',
        address_line: '',
        city: '',
        postal_code: '',
        country: region === 'bd' ? 'Bangladesh' : '',
        country_code: region === 'bd' ? 'BD' : '',
        notes: '',
    });
    const totals = useMemo(() => {
        const subtotal = quote.unit_price_cents * quantity;
        const shipping = quote.shipping_cents;
        return { subtotal, shipping, total: subtotal + shipping };
    }, [quantity, quote]);
    const chargeTotal =
        quote.total_cents > 0 ? Math.round((totals.total * quote.charge_cents) / quote.total_cents) : totals.total;
    const payingWithWallet = form.data.payment_method === 'wallet';
    const shortfall = payingWithWallet ? chargeTotal - wallet.available_cents : 0;

    function changeQuantity(next: number) {
        const value = Math.max(1, Math.min(10, next));
        setQuantity(value);
        form.setData('quantity', String(value));
    }

    function submit(event: React.FormEvent) {
        event.preventDefault();
        form.post(`/merch/checkout/${design.public_id}`);
    }

    return (
        <Layout>
            <div className="mx-auto w-full max-w-6xl px-4 py-10 sm:px-6 lg:py-14">
                <Link
                    href={`/merch/${product.slug}?region=${region}&photo=${photo.slug}`}
                    className="inline-flex items-center gap-1.5 text-xs text-muted transition hover:text-ink"
                >
                    <ArrowLeft className="size-3.5" />
                    Back to the studio
                </Link>

                <div className="mt-5 flex flex-wrap items-end justify-between gap-4">
                    <div>
                        <div className="flex items-center gap-2 text-[10px] font-semibold uppercase tracking-[0.2em] text-muted">
                            <ShieldCheck className="size-3.5 text-accent" />
                            Secure checkout
                        </div>
                        <h1 className="mt-2 font-display text-5xl tracking-tight">Finish your piece</h1>
                        <p className="mt-2 max-w-xl text-sm leading-relaxed text-muted">
                            We charge your Naba wallet, generate a print-ready file at 300 DPI, and route the order to a
                            print partner.
                        </p>
                    </div>
                    <div className="inline-flex rounded-full border border-line bg-surface p-1 text-[11px] font-semibold">
                        <Link
                            href={`/merch/checkout/${design.public_id}?region=bd`}
                            className={cn(
                                'rounded-full px-4 py-2',
                                region === 'bd' ? 'bg-ink text-canvas' : 'text-muted',
                            )}
                        >
                            Deliver in Bangladesh
                        </Link>
                        <Link
                            href={`/merch/checkout/${design.public_id}?region=global`}
                            className={cn(
                                'rounded-full px-4 py-2',
                                region === 'global' ? 'bg-ink text-canvas' : 'text-muted',
                            )}
                        >
                            International
                        </Link>
                    </div>
                </div>

                <form onSubmit={submit} className="mt-8 grid gap-6 lg:grid-cols-[1fr_380px]">
                    <div className="rounded-3xl border border-line bg-surface p-5 sm:p-6">
                        <h2 className="font-display text-2xl tracking-tight">Delivery details</h2>
                        <p className="mt-1 text-xs text-muted">
                            {region === 'bd'
                                ? 'A local print partner in Dhaka produces and ships this order.'
                                : 'An international print hub near the destination produces this order.'}
                        </p>

                        <div className="mt-5 grid gap-4 sm:grid-cols-2">
                            <Field label="Full name" error={form.errors.contact_name}>
                                <input
                                    value={form.data.contact_name}
                                    onChange={(event) => form.setData('contact_name', event.target.value)}
                                    className="field"
                                    autoComplete="name"
                                    placeholder="Your name"
                                />
                            </Field>
                            <Field label="Phone" error={form.errors.contact_phone}>
                                <input
                                    value={form.data.contact_phone}
                                    onChange={(event) => form.setData('contact_phone', event.target.value)}
                                    className="field"
                                    autoComplete="tel"
                                    placeholder="+880 17 0000 0000"
                                />
                            </Field>
                            <div className="sm:col-span-2">
                                <Field label="Address" error={form.errors.address_line}>
                                    <textarea
                                        value={form.data.address_line}
                                        onChange={(event) => form.setData('address_line', event.target.value)}
                                        className="field min-h-24 resize-y"
                                        autoComplete="street-address"
                                        placeholder="House, road, area"
                                    />
                                </Field>
                            </div>
                            <Field label="City" error={form.errors.city}>
                                <input
                                    value={form.data.city}
                                    onChange={(event) => form.setData('city', event.target.value)}
                                    className="field"
                                    autoComplete="address-level2"
                                />
                            </Field>
                            <Field label="Postcode (optional)" error={form.errors.postal_code}>
                                <input
                                    value={form.data.postal_code}
                                    onChange={(event) => form.setData('postal_code', event.target.value)}
                                    className="field"
                                    autoComplete="postal-code"
                                />
                            </Field>
                            <Field label="Country" error={form.errors.country}>
                                <input
                                    value={form.data.country}
                                    onChange={(event) => form.setData('country', event.target.value)}
                                    className="field"
                                    autoComplete="country-name"
                                />
                            </Field>
                            <Field label="Country code (ISO 2)" error={form.errors.country_code}>
                                <input
                                    value={form.data.country_code}
                                    onChange={(event) => form.setData('country_code', event.target.value.toUpperCase())}
                                    className="field"
                                    maxLength={2}
                                    placeholder="BD"
                                    autoComplete="country"
                                />
                            </Field>
                            <Field label="Order note (optional)" error={form.errors.notes}>
                                <input
                                    value={form.data.notes}
                                    onChange={(event) => form.setData('notes', event.target.value)}
                                    className="field"
                                    placeholder="Gift note, delivery instruction"
                                />
                            </Field>
                        </div>

                        <div className="mt-6">
                            <p className="text-xs font-semibold">Payment method</p>
                            <div className="mt-2 grid gap-2 sm:grid-cols-2">
                                <button
                                    type="button"
                                    onClick={() => form.setData('payment_method', 'wallet')}
                                    className={cn(
                                        'rounded-2xl border px-4 py-3 text-left transition',
                                        payingWithWallet ? 'border-ink bg-panel' : 'border-line hover:border-ink/30',
                                    )}
                                >
                                    <span className="text-xs font-semibold">Naba wallet</span>
                                    <span className="mt-1 block text-[11px] text-muted">
                                        Balance {formatMoney(wallet.available_cents, wallet.currency)}
                                    </span>
                                </button>
                                {region === 'bd' && (
                                    <button
                                        type="button"
                                        onClick={() => form.setData('payment_method', 'cod')}
                                        className={cn(
                                            'rounded-2xl border px-4 py-3 text-left transition',
                                            !payingWithWallet
                                                ? 'border-ink bg-panel'
                                                : 'border-line hover:border-ink/30',
                                        )}
                                    >
                                        <span className="text-xs font-semibold">Cash on delivery</span>
                                        <span className="mt-1 block text-[11px] text-muted">
                                            Pay the courier when the parcel arrives
                                        </span>
                                    </button>
                                )}
                            </div>
                        </div>

                        <div className="mt-6 flex items-center justify-between rounded-2xl border border-line bg-panel/60 px-4 py-3">
                            <div>
                                <p className="text-xs font-semibold">Quantity</p>
                                <p className="mt-0.5 text-[11px] text-muted">Up to 10 pieces per order</p>
                            </div>
                            <div className="flex items-center gap-1 rounded-full border border-line bg-surface p-1">
                                <button
                                    type="button"
                                    onClick={() => changeQuantity(quantity - 1)}
                                    className="flex size-8 items-center justify-center rounded-full text-lg text-muted transition hover:bg-panel hover:text-ink"
                                    aria-label="Decrease quantity"
                                >
                                    −
                                </button>
                                <span className="w-8 text-center text-sm font-semibold">{quantity}</span>
                                <button
                                    type="button"
                                    onClick={() => changeQuantity(quantity + 1)}
                                    className="flex size-8 items-center justify-center rounded-full text-lg text-muted transition hover:bg-panel hover:text-ink"
                                    aria-label="Increase quantity"
                                >
                                    +
                                </button>
                            </div>
                        </div>

                        <div className="mt-5 flex items-start gap-2 rounded-2xl border border-line px-4 py-3 text-[11px] leading-relaxed text-muted">
                            <Truck className="mt-0.5 size-4 shrink-0 text-accent" />
                            Estimated delivery in {quote.estimated_days_min}–{quote.estimated_days_max} days after
                            production. Tracking is added when the parcel leaves the print partner.
                        </div>
                    </div>

                    <aside className="lg:sticky lg:top-24 lg:self-start">
                        <div className="overflow-hidden rounded-3xl border border-line bg-surface">
                            <MockupPreview
                                mockup={product.mockup}
                                colorHex={variant.color_hex}
                                photoUrl={photoAsset(photo, 'medium')}
                                photoAlt={photo.title}
                                mockupImage={
                                    product.mockup_image_path ? `/images/${product.mockup_image_path}` : undefined
                                }
                                print={{
                                    x: product.print_x,
                                    y: product.print_y,
                                    width: product.print_width,
                                    height: product.print_height,
                                }}
                                transform={design.transform}
                                className="aspect-square"
                            />
                            <div className="p-5">
                                <p className="text-[10px] font-semibold uppercase tracking-[0.18em] text-muted">
                                    {product.name}
                                </p>
                                <h2 className="mt-1 font-display text-2xl leading-tight tracking-tight">
                                    {photo.title}
                                </h2>
                                <p className="mt-1 text-xs text-muted">
                                    {variant.name} · {photo.author}
                                </p>

                                <div className="mt-4 space-y-1.5 border-t border-line pt-4 text-xs">
                                    <SummaryRow
                                        label={`${formatMoney(quote.unit_price_cents, quote.currency)} × ${quantity}`}
                                        value={formatMoney(totals.subtotal, quote.currency)}
                                    />
                                    <SummaryRow label="Shipping" value={formatMoney(totals.shipping, quote.currency)} />
                                    {quote.charge_currency !== quote.currency && (
                                        <SummaryRow
                                            label={`Wallet charge (${quote.charge_currency})`}
                                            value={formatMoney(chargeTotal, quote.charge_currency)}
                                            muted
                                        />
                                    )}
                                    {quote.royalty_cents > 0 && (
                                        <SummaryRow
                                            label={`Artist royalty (${quote.royalty_percent}%)`}
                                            value={formatMoney(quote.royalty_cents * quantity, quote.currency)}
                                            muted
                                        />
                                    )}
                                    <div className="flex items-center justify-between pt-2 text-base font-semibold">
                                        <span>Total</span>
                                        <span>{formatMoney(totals.total, quote.currency)}</span>
                                    </div>
                                </div>

                                <div className="mt-4 rounded-2xl border border-line bg-panel/60 p-3">
                                    {!payingWithWallet ? (
                                        <div className="flex items-start gap-2 text-[11px] leading-relaxed text-muted">
                                            <Truck className="mt-0.5 size-4 shrink-0 text-accent" />
                                            Cash on delivery. The courier collects{' '}
                                            {formatMoney(totals.total, quote.currency)} when the parcel is delivered.
                                            The artist royalty is released after collection.
                                        </div>
                                    ) : (
                                        <>
                                            <div className="flex items-center justify-between text-xs">
                                                <span className="inline-flex items-center gap-1.5 text-muted">
                                                    <Wallet className="size-3.5" />
                                                    Wallet balance
                                                </span>
                                                <span className="font-semibold">
                                                    {formatMoney(wallet.available_cents, wallet.currency)}
                                                </span>
                                            </div>
                                            {shortfall > 0 ? (
                                                <div className="mt-2">
                                                    <p className="text-[11px] font-medium text-red-500">
                                                        You need {formatMoney(shortfall, wallet.currency)} more.
                                                    </p>
                                                    <Link
                                                        href="/studio/wallet"
                                                        className="mt-2 inline-flex h-8 items-center rounded-full bg-ink px-3 text-[11px] font-semibold text-canvas"
                                                    >
                                                        Top up wallet
                                                    </Link>
                                                </div>
                                            ) : (
                                                <p className="mt-2 inline-flex items-center gap-1 text-[11px] text-emerald-600">
                                                    <Check className="size-3.5" />
                                                    Enough balance for this order
                                                </p>
                                            )}
                                        </>
                                    )}
                                </div>

                                {Object.values(form.errors).length > 0 && (
                                    <p className="mt-3 rounded-xl border border-red-500/20 bg-red-500/5 px-3 py-2 text-[11px] font-medium text-red-600">
                                        {Object.values(form.errors)[0]}
                                    </p>
                                )}

                                <button
                                    type="submit"
                                    disabled={form.processing || (payingWithWallet && shortfall > 0)}
                                    className="mt-4 inline-flex h-11 w-full items-center justify-center gap-2 rounded-full bg-ink text-sm font-semibold text-canvas transition hover:bg-accent hover:text-accent-ink disabled:cursor-not-allowed disabled:opacity-40"
                                >
                                    {form.processing ? (
                                        <Loader2 className="size-4 animate-spin" />
                                    ) : (
                                        <ShieldCheck className="size-4" />
                                    )}
                                    Place order · {formatMoney(chargeTotal, quote.charge_currency)}
                                </button>
                                <p className="mt-2 text-center text-[10px] text-muted">
                                    Charged from your Naba wallet.{' '}
                                    {money.demo_topups
                                        ? 'Demo top-ups are enabled.'
                                        : 'Top up with bKash, card, or Stripe.'}
                                </p>
                            </div>
                        </div>
                    </aside>
                </form>
            </div>
        </Layout>
    );
}

function Field({ label, error, children }: { label: string; error?: string; children: React.ReactNode }) {
    return (
        <label className="block">
            <span className="text-[11px] font-semibold text-muted">{label}</span>
            <div className="mt-1.5">{children}</div>
            {error && <span className="mt-1 block text-[11px] font-medium text-red-500">{error}</span>}
        </label>
    );
}

function SummaryRow({ label, value, muted = false }: { label: string; value: string; muted?: boolean }) {
    return (
        <div className="flex items-center justify-between">
            <span className={muted ? 'text-muted' : 'text-muted'}>{label}</span>
            <span className={muted ? 'font-medium text-muted' : 'font-medium text-ink'}>{value}</span>
        </div>
    );
}
