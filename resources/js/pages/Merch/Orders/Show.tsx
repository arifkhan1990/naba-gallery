import { Link, router, useForm } from '@inertiajs/react';
import { ArrowLeft, Box, CheckCircle2, Clock3, MapPin, PackageCheck, Printer, Truck } from 'lucide-react';

import Layout from '../../../components/Layout';
import type { MerchOrder, MerchOrderStatus, MerchReturn } from '../../../types';
import { cn, formatDateTime, formatMoney } from '../../../lib/utils';

interface Props {
    order: MerchOrder;
    can_cancel: boolean;
    returns: MerchReturn[];
    can_request_return: boolean;
}

const steps: Array<{ status: MerchOrderStatus; label: string; icon: typeof Box }> = [
    { status: 'paid', label: 'Paid', icon: CheckCircle2 },
    { status: 'in_production', label: 'In production', icon: Printer },
    { status: 'shipped', label: 'Shipped', icon: Truck },
    { status: 'delivered', label: 'Delivered', icon: PackageCheck },
];

const reached: Record<MerchOrderStatus, number> = {
    pending_payment: 0,
    paid: 1,
    in_production: 2,
    shipped: 3,
    delivered: 4,
    cancelled: -1,
    refunded: -1,
};

export default function MerchOrderShow({ order, can_cancel, returns, can_request_return }: Props) {
    const active = reached[order.status];
    const cancelled = active < 0;

    const requestForm = useForm({
        kind: 'replacement',
        reason: '',
        evidence: '',
    });

    function submitReturn(event: React.FormEvent) {
        event.preventDefault();
        requestForm.post(`/merch/orders/${order.reference}/returns`, { preserveScroll: true });
    }

    function cancel() {
        if (!window.confirm('Cancel this order? The amount will return to your wallet.')) {
            return;
        }

        router.delete(`/merch/orders/${order.reference}`);
    }

    return (
        <Layout>
            <div className="mx-auto w-full max-w-5xl px-4 py-10 sm:px-6 lg:py-14">
                <Link
                    href="/merch/orders"
                    className="inline-flex items-center gap-1.5 text-xs text-muted transition hover:text-ink"
                >
                    <ArrowLeft className="size-3.5" />
                    All orders
                </Link>

                <div className="mt-5 flex flex-wrap items-start justify-between gap-4">
                    <div>
                        <p className="text-[10px] font-semibold uppercase tracking-[0.2em] text-muted">
                            Order {order.reference}
                        </p>
                        <h1 className="mt-2 font-display text-5xl tracking-tight">Made for you</h1>
                        <p className="mt-1 text-xs text-muted">Placed {formatDateTime(order.placed_at)}</p>
                    </div>
                    <div className="flex flex-col items-end gap-2">
                        <Link
                            href={`/merch/orders/${order.reference}/invoice`}
                            className="text-[11px] font-semibold text-accent hover:underline"
                        >
                            View invoice
                        </Link>
                        <div className="rounded-2xl border border-line bg-surface px-4 py-3 text-right">
                            <p className="text-[10px] uppercase tracking-[0.14em] text-muted">Total</p>
                            <p className="mt-0.5 text-lg font-semibold">
                                {formatMoney(order.total_cents, order.currency)}
                            </p>
                            <p className="text-[10px] text-muted">
                                {order.payment_method === 'cod' ? 'Cash on delivery' : 'Paid from wallet'}
                            </p>
                        </div>
                    </div>
                </div>

                <div className="mt-8 rounded-3xl border border-line bg-surface p-5 sm:p-6">
                    <div className="flex flex-wrap items-center gap-3">
                        {steps.map((step, index) => {
                            const Icon = step.icon;
                            const done = active >= index + 1;
                            const current = active === index + 1;

                            return (
                                <div key={step.status} className="flex flex-1 items-center gap-3">
                                    <div
                                        className={cn(
                                            'flex size-9 shrink-0 items-center justify-center rounded-full border',
                                            done
                                                ? 'border-emerald-500/30 bg-emerald-500/10 text-emerald-600'
                                                : 'border-line bg-panel text-muted/50',
                                        )}
                                    >
                                        <Icon className="size-4" />
                                    </div>
                                    <div className="min-w-0">
                                        <p className={cn('text-xs font-semibold', done ? 'text-ink' : 'text-muted')}>
                                            {step.label}
                                        </p>
                                        <p className="text-[10px] text-muted">
                                            {current ? 'Current stage' : done ? 'Complete' : 'Waiting'}
                                        </p>
                                    </div>
                                    {index < steps.length - 1 && (
                                        <div
                                            className={cn(
                                                'hidden h-px flex-1 sm:block',
                                                done ? 'bg-emerald-500/30' : 'bg-line',
                                            )}
                                        />
                                    )}
                                </div>
                            );
                        })}
                    </div>

                    {cancelled && (
                        <div className="mt-5 rounded-2xl border border-red-500/20 bg-red-500/5 px-4 py-3 text-xs text-red-600">
                            This order was {order.status}. The amount was returned to your wallet.
                        </div>
                    )}

                    {order.tracking_number && (
                        <div className="mt-5 flex flex-wrap items-center gap-3 rounded-2xl border border-line bg-panel/60 px-4 py-3 text-xs">
                            <Truck className="size-4 text-accent" />
                            <span className="font-semibold">{order.courier}</span>
                            <span className="text-muted">{order.tracking_number}</span>
                            {order.tracking_url && (
                                <a
                                    href={order.tracking_url}
                                    target="_blank"
                                    rel="noreferrer"
                                    className="ml-auto font-semibold text-accent"
                                >
                                    Track parcel
                                </a>
                            )}
                        </div>
                    )}
                </div>

                <div className="mt-6 grid gap-6 lg:grid-cols-[1fr_340px]">
                    <section className="space-y-3">
                        {(order.items ?? []).map((item) => {
                            const snapshot = item.snapshot;
                            const preview = snapshot.preview_path
                                ? `/images/${snapshot.preview_path}`
                                : `/images/${snapshot.photo_storage_path}/thumb.jpg`;

                            return (
                                <div key={item.id} className="flex gap-4 rounded-3xl border border-line bg-surface p-4">
                                    <div className="size-28 shrink-0 overflow-hidden rounded-2xl bg-panel">
                                        <img
                                            src={preview}
                                            alt={snapshot.photo_title}
                                            className="h-full w-full object-cover"
                                        />
                                    </div>
                                    <div className="min-w-0 flex-1">
                                        <p className="text-[10px] font-semibold uppercase tracking-[0.16em] text-muted">
                                            {snapshot.product_name}
                                        </p>
                                        <h2 className="mt-1 truncate font-display text-2xl tracking-tight">
                                            {snapshot.photo_title}
                                        </h2>
                                        <p className="mt-1 text-xs text-muted">
                                            {snapshot.variant_name} · Qty {item.quantity}
                                        </p>
                                        <p className="mt-2 text-[11px] text-muted">
                                            Photograph by {snapshot.photo_author}
                                            {snapshot.rights_holder
                                                ? ` · rights held by ${snapshot.rights_holder}`
                                                : ''}
                                        </p>
                                        <div className="mt-3 flex items-center justify-between border-t border-line pt-3 text-sm">
                                            <span className="text-muted">
                                                {formatMoney(item.unit_price_cents, item.currency)} each
                                            </span>
                                            <span className="font-semibold">
                                                {formatMoney(item.unit_price_cents * item.quantity, item.currency)}
                                            </span>
                                        </div>
                                    </div>
                                </div>
                            );
                        })}

                        {returns.length > 0 && (
                            <div className="rounded-3xl border border-line bg-surface p-5">
                                <h2 className="font-display text-2xl tracking-tight">Support requests</h2>
                                <div className="mt-3 space-y-2">
                                    {returns.map((entry) => (
                                        <div
                                            key={entry.id}
                                            className="rounded-2xl border border-line bg-panel/50 p-3 text-xs"
                                        >
                                            <div className="flex items-center justify-between gap-3">
                                                <span className="font-semibold capitalize">
                                                    {entry.kind} · {entry.status}
                                                </span>
                                                <span className="text-[10px] text-muted">
                                                    {formatDateTime(entry.requested_at)}
                                                </span>
                                            </div>
                                            <p className="mt-1 leading-relaxed text-muted">{entry.reason}</p>
                                            {entry.admin_note && (
                                                <p className="mt-1 rounded-lg bg-surface px-2 py-1 text-[11px] text-muted">
                                                    Studio: {entry.admin_note}
                                                </p>
                                            )}
                                            {entry.replacement_order_id && (
                                                <p className="mt-1 text-[11px] font-medium text-emerald-600">
                                                    Replacement order created.
                                                </p>
                                            )}
                                        </div>
                                    ))}
                                </div>
                            </div>
                        )}

                        {can_request_return && (
                            <form onSubmit={submitReturn} className="rounded-3xl border border-line bg-surface p-5">
                                <h2 className="font-display text-2xl tracking-tight">Something wrong?</h2>
                                <p className="mt-1 text-[11px] leading-relaxed text-muted">
                                    Report a defect or a materially different item within 14 days of delivery. We will
                                    arrange a replacement or refund after review.
                                </p>
                                <div className="mt-4 grid gap-3 sm:grid-cols-[160px_1fr]">
                                    <label className="block">
                                        <span className="text-[10px] font-semibold uppercase tracking-[0.14em] text-muted">
                                            Resolution
                                        </span>
                                        <select
                                            value={requestForm.data.kind}
                                            onChange={(event) => requestForm.setData('kind', event.target.value)}
                                            className="field mt-1.5"
                                        >
                                            <option value="replacement">Replacement</option>
                                            <option value="refund">Refund</option>
                                        </select>
                                    </label>
                                    <label className="block">
                                        <span className="text-[10px] font-semibold uppercase tracking-[0.14em] text-muted">
                                            What went wrong?
                                        </span>
                                        <textarea
                                            value={requestForm.data.reason}
                                            onChange={(event) => requestForm.setData('reason', event.target.value)}
                                            className="field mt-1.5 min-h-20"
                                            placeholder="Describe the defect, damage, or difference"
                                        />
                                    </label>
                                </div>
                                <label className="mt-3 block">
                                    <span className="text-[10px] font-semibold uppercase tracking-[0.14em] text-muted">
                                        Evidence (optional)
                                    </span>
                                    <input
                                        value={requestForm.data.evidence}
                                        onChange={(event) => requestForm.setData('evidence', event.target.value)}
                                        className="field mt-1.5"
                                        placeholder="Photo links, order notes, or courier reference"
                                    />
                                </label>
                                {Object.values(requestForm.errors).length > 0 && (
                                    <p className="mt-2 text-[11px] font-medium text-red-500">
                                        {Object.values(requestForm.errors)[0]}
                                    </p>
                                )}
                                <button
                                    type="submit"
                                    disabled={requestForm.processing}
                                    className="mt-3 inline-flex h-9 items-center rounded-full bg-ink px-4 text-xs font-semibold text-canvas disabled:opacity-50"
                                >
                                    Send request
                                </button>
                            </form>
                        )}

                        {can_cancel && (
                            <button
                                type="button"
                                onClick={cancel}
                                className="rounded-full border border-red-300 px-4 py-2 text-xs font-semibold text-red-600 transition hover:bg-red-50 dark:hover:bg-red-950/30"
                            >
                                Cancel order and refund
                            </button>
                        )}
                    </section>

                    <aside className="space-y-4">
                        <div className="rounded-3xl border border-line bg-surface p-5">
                            <div className="flex items-center gap-2 text-xs font-semibold">
                                <MapPin className="size-4 text-accent" />
                                Delivery address
                            </div>
                            <div className="mt-3 space-y-0.5 text-xs leading-relaxed text-muted">
                                <p className="font-semibold text-ink">{order.contact_name}</p>
                                <p>{order.contact_phone}</p>
                                <p>{order.address_line}</p>
                                <p>
                                    {order.city}
                                    {order.postal_code ? `, ${order.postal_code}` : ''}
                                </p>
                                <p>{order.country}</p>
                            </div>
                        </div>

                        <div className="rounded-3xl border border-line bg-surface p-5 text-xs">
                            <p className="font-semibold">Payment</p>
                            <div className="mt-3 space-y-1.5 text-muted">
                                <div className="flex justify-between">
                                    <span>Subtotal</span>
                                    <span>{formatMoney(order.subtotal_cents, order.currency)}</span>
                                </div>
                                <div className="flex justify-between">
                                    <span>Shipping</span>
                                    <span>{formatMoney(order.shipping_cents, order.currency)}</span>
                                </div>
                                <div className="flex justify-between text-muted">
                                    <span>Payment</span>
                                    <span className="capitalize">{order.payment_status.replaceAll('_', ' ')}</span>
                                </div>
                                <div className="flex justify-between border-t border-line pt-1.5 font-semibold text-ink">
                                    <span>Total</span>
                                    <span>{formatMoney(order.total_cents, order.currency)}</span>
                                </div>
                                {order.charge_currency !== order.currency && (
                                    <div className="flex justify-between pt-1 text-muted">
                                        <span>Charged from wallet</span>
                                        <span>{formatMoney(order.charge_cents, order.charge_currency)}</span>
                                    </div>
                                )}
                            </div>
                        </div>

                        <div className="rounded-3xl border border-line bg-panel/60 p-5 text-[11px] leading-relaxed text-muted">
                            <Clock3 className="mb-2 size-4 text-accent" />
                            Printed on demand by a Naba partner. The artist's royalty is released when the parcel is
                            handed to the courier.
                        </div>
                    </aside>
                </div>
            </div>
        </Layout>
    );
}
