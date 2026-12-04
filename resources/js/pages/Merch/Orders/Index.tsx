import { Link } from '@inertiajs/react';
import { ArrowRight, Box, PackageCheck, Truck } from 'lucide-react';

import Layout from '../../../components/Layout';
import type { MerchOrder, MerchOrderStatus, Paginator } from '../../../types';
import { cn, formatDateTime, formatMoney } from '../../../lib/utils';

interface Props {
    orders: Paginator<MerchOrder>;
}

const statusStyles: Record<MerchOrderStatus, string> = {
    pending_payment: 'bg-amber-500/10 text-amber-600',
    paid: 'bg-blue-500/10 text-blue-600',
    in_production: 'bg-indigo-500/10 text-indigo-600',
    shipped: 'bg-emerald-500/10 text-emerald-600',
    delivered: 'bg-emerald-600/10 text-emerald-700',
    cancelled: 'bg-red-500/10 text-red-600',
    refunded: 'bg-red-500/10 text-red-600',
};

export default function MerchOrdersIndex({ orders }: Props) {
    return (
        <Layout>
            <div className="mx-auto w-full max-w-5xl px-4 py-10 sm:px-6 lg:py-14">
                <div className="flex flex-wrap items-end justify-between gap-4">
                    <div>
                        <p className="text-[10px] font-semibold uppercase tracking-[0.2em] text-muted">Merch studio</p>
                        <h1 className="mt-2 font-display text-5xl tracking-tight">Your orders</h1>
                        <p className="mt-2 max-w-xl text-sm text-muted">
                            Every order is printed on demand. Royalties reach the photographer when the parcel ships.
                        </p>
                    </div>
                    <Link
                        href="/merch"
                        className="inline-flex h-10 items-center gap-2 rounded-full bg-ink px-5 text-sm font-semibold text-canvas transition hover:bg-accent hover:text-accent-ink"
                    >
                        <Box className="size-4" />
                        Browse products
                    </Link>
                </div>

                <div className="mt-8 space-y-3">
                    {orders.data.map((order) => {
                        const item = order.items?.[0];
                        const photo = item?.snapshot;
                        const preview = photo?.preview_path
                            ? `/images/${photo.preview_path}`
                            : photo
                              ? `/images/${photo.photo_storage_path}/thumb.jpg`
                              : null;

                        return (
                            <Link
                                key={order.id}
                                href={`/merch/orders/${order.reference}`}
                                className="flex flex-col gap-4 rounded-3xl border border-line bg-surface p-4 transition hover:border-ink/25 hover:shadow-lg sm:flex-row sm:items-center"
                            >
                                <div className="flex min-w-0 flex-1 items-center gap-3">
                                    <div className="size-20 shrink-0 overflow-hidden rounded-2xl bg-panel">
                                        {preview ? (
                                            <img
                                                src={preview}
                                                alt={photo?.photo_title ?? ''}
                                                className="h-full w-full object-cover"
                                            />
                                        ) : (
                                            <div className="flex h-full w-full items-center justify-center text-muted">
                                                <Box className="size-5" />
                                            </div>
                                        )}
                                    </div>
                                    <div className="min-w-0">
                                        <div className="flex flex-wrap items-center gap-2">
                                            <span className="text-[10px] font-semibold uppercase tracking-[0.16em] text-muted">
                                                {order.reference}
                                            </span>
                                            <span
                                                className={cn(
                                                    'rounded-full px-2 py-0.5 text-[10px] font-semibold capitalize',
                                                    statusStyles[order.status],
                                                )}
                                            >
                                                {order.payment_method === 'cod' && order.payment_status === 'unpaid'
                                                    ? 'COD unpaid'
                                                    : order.status.replaceAll('_', ' ')}
                                            </span>
                                        </div>
                                        <p className="mt-1 truncate font-display text-xl tracking-tight">
                                            {photo?.photo_title ?? 'Custom piece'}
                                        </p>
                                        <p className="truncate text-xs text-muted">
                                            {photo?.product_name} · {photo?.variant_name} · Qty {item?.quantity ?? 1}
                                        </p>
                                        <p className="mt-1 text-[11px] text-muted">{formatDateTime(order.placed_at)}</p>
                                    </div>
                                </div>

                                <div className="flex items-center justify-between gap-4 sm:flex-col sm:items-end">
                                    <p className="text-sm font-semibold">
                                        {formatMoney(order.total_cents, order.currency)}
                                    </p>
                                    {order.status === 'shipped' ? (
                                        <span className="inline-flex items-center gap-1 text-[11px] font-semibold text-emerald-600">
                                            <Truck className="size-3.5" />
                                            On the way
                                        </span>
                                    ) : order.status === 'delivered' ? (
                                        <span className="inline-flex items-center gap-1 text-[11px] font-semibold text-emerald-700">
                                            <PackageCheck className="size-3.5" />
                                            Delivered
                                        </span>
                                    ) : (
                                        <span className="inline-flex items-center gap-1 text-[11px] text-muted">
                                            View order
                                            <ArrowRight className="size-3.5" />
                                        </span>
                                    )}
                                </div>
                            </Link>
                        );
                    })}
                </div>

                {orders.data.length === 0 && (
                    <div className="mt-8 rounded-3xl border border-dashed border-line px-6 py-20 text-center">
                        <Box className="mx-auto size-8 text-muted/40" />
                        <h2 className="mt-4 font-display text-3xl tracking-tight">Nothing printed yet</h2>
                        <p className="mx-auto mt-2 max-w-sm text-sm text-muted">
                            Pick a photograph and a product in the merch studio to place your first order.
                        </p>
                        <Link
                            href="/merch"
                            className="mt-5 inline-flex h-10 items-center gap-2 rounded-full bg-ink px-5 text-sm font-semibold text-canvas"
                        >
                            Open the merch studio
                            <ArrowRight className="size-4" />
                        </Link>
                    </div>
                )}

                {orders.last_page > 1 && (
                    <div className="mt-6 flex items-center justify-center gap-2">
                        {orders.links.map((link, index) =>
                            link.url ? (
                                <Link
                                    key={index}
                                    href={link.url}
                                    className={cn(
                                        'flex size-8 items-center justify-center rounded-full border text-xs font-semibold',
                                        link.active ? 'border-ink bg-ink text-canvas' : 'border-line text-muted',
                                    )}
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
