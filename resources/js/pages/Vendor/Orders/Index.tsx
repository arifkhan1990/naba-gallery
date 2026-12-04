import { Link } from '@inertiajs/react';
import { ArrowRight, Box, MapPin, Printer } from 'lucide-react';

import Layout from '../../../components/Layout';
import type { MerchOrder, MerchVendor, Paginator } from '../../../types';
import { cn, formatDateTime, formatMoney } from '../../../lib/utils';

interface Props {
    vendor: MerchVendor;
    orders: Paginator<MerchOrder>;
}

const statusStyles: Record<string, string> = {
    paid: 'bg-blue-500/10 text-blue-600',
    in_production: 'bg-indigo-500/10 text-indigo-600',
    shipped: 'bg-emerald-500/10 text-emerald-600',
    delivered: 'bg-emerald-600/10 text-emerald-700',
    cancelled: 'bg-red-500/10 text-red-600',
};

export default function VendorOrdersIndex({ vendor, orders }: Props) {
    return (
        <Layout>
            <div className="mx-auto w-full max-w-5xl px-4 py-10 sm:px-6 lg:py-14">
                <div className="flex flex-wrap items-end justify-between gap-4">
                    <div>
                        <div className="flex items-center gap-2 text-[10px] font-semibold uppercase tracking-[0.2em] text-muted">
                            <Printer className="size-3.5 text-accent" />
                            Print partner
                        </div>
                        <h1 className="mt-2 font-display text-5xl tracking-tight">{vendor.name}</h1>
                        <p className="mt-2 text-sm text-muted">
                            {vendor.city ?? 'Production queue'} · Download print files, move orders through production,
                            and add tracking.
                        </p>
                    </div>
                    <div className="rounded-2xl border border-line bg-surface px-4 py-3 text-right">
                        <p className="text-[10px] uppercase tracking-[0.14em] text-muted">Open orders</p>
                        <p className="mt-0.5 text-lg font-semibold">
                            {orders.data.filter((order) => order.status !== 'delivered').length}
                        </p>
                    </div>
                </div>

                <div className="mt-8 space-y-3">
                    {orders.data.map((order) => {
                        const item = order.items?.[0];
                        const snapshot = item?.snapshot;
                        const preview = snapshot?.preview_path
                            ? `/images/${snapshot.preview_path}`
                            : snapshot
                              ? `/images/${snapshot.photo_storage_path}/thumb.jpg`
                              : null;

                        return (
                            <Link
                                key={order.id}
                                href={`/vendor/orders/${order.reference}`}
                                className="flex flex-col gap-4 rounded-3xl border border-line bg-surface p-4 transition hover:border-ink/25 hover:shadow-lg sm:flex-row sm:items-center"
                            >
                                <div className="size-20 shrink-0 overflow-hidden rounded-2xl bg-panel">
                                    {preview ? (
                                        <img src={preview} alt="" className="h-full w-full object-cover" />
                                    ) : (
                                        <div className="flex h-full w-full items-center justify-center text-muted">
                                            <Box className="size-5" />
                                        </div>
                                    )}
                                </div>
                                <div className="min-w-0 flex-1">
                                    <div className="flex flex-wrap items-center gap-2">
                                        <span className="text-[10px] font-semibold uppercase tracking-[0.16em] text-muted">
                                            {order.reference}
                                        </span>
                                        <span
                                            className={cn(
                                                'rounded-full px-2 py-0.5 text-[10px] font-semibold capitalize',
                                                statusStyles[order.status] ?? 'bg-panel text-muted',
                                            )}
                                        >
                                            {order.payment_method === 'cod' && order.payment_status === 'unpaid'
                                                ? 'COD unpaid'
                                                : order.status.replaceAll('_', ' ')}
                                        </span>
                                    </div>
                                    <p className="mt-1 font-display text-xl tracking-tight">
                                        {snapshot?.product_name ?? 'Custom piece'} · {snapshot?.variant_name}
                                    </p>
                                    <p className="mt-1 flex items-center gap-1 text-[11px] text-muted">
                                        <MapPin className="size-3" />
                                        {order.city}, {order.country} · Qty {item?.quantity ?? 1}
                                    </p>
                                    <p className="mt-0.5 text-[10px] text-muted">{formatDateTime(order.placed_at)}</p>
                                </div>
                                <div className="flex items-center justify-between gap-3 sm:flex-col sm:items-end">
                                    <p className="text-sm font-semibold">
                                        {formatMoney(order.total_cents, order.currency)}
                                    </p>
                                    <span className="inline-flex items-center gap-1 text-[11px] font-semibold text-accent">
                                        Open job
                                        <ArrowRight className="size-3.5" />
                                    </span>
                                </div>
                            </Link>
                        );
                    })}
                </div>

                {orders.data.length === 0 && (
                    <div className="mt-8 rounded-3xl border border-dashed border-line px-6 py-20 text-center">
                        <Printer className="mx-auto size-8 text-muted/40" />
                        <h2 className="mt-4 font-display text-3xl tracking-tight">The queue is clear</h2>
                        <p className="mt-2 text-sm text-muted">New print jobs will appear here.</p>
                    </div>
                )}
            </div>
        </Layout>
    );
}
