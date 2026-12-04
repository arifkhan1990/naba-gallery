import { Link } from '@inertiajs/react';
import { ArrowUpRight, Box } from 'lucide-react';

import AdminLayout from '../../../components/admin/AdminLayout';
import type { MerchOrder, Paginator } from '../../../types';
import { formatDateTime, formatMoney } from '../../../lib/utils';

interface Props {
    orders: Paginator<MerchOrder>;
}

export default function AdminMerchOrders({ orders }: Props) {
    return (
        <AdminLayout title="Merch orders" subtitle="Production, fulfilment, and royalties">
            <div className="overflow-hidden rounded-2xl border border-white/10 bg-white/[0.03]">
                <div className="grid grid-cols-[1.4fr_1fr_0.8fr_0.6fr] gap-3 border-b border-white/10 px-4 py-3 text-[10px] font-semibold uppercase tracking-[0.14em] text-white/30">
                    <span>Order</span>
                    <span>Customer</span>
                    <span>Total</span>
                    <span className="text-right">Status</span>
                </div>

                {orders.data.map((order) => (
                    <Link
                        key={order.id}
                        href={`/admin/merch/orders/${order.id}`}
                        className="grid grid-cols-[1.4fr_1fr_0.8fr_0.6fr] items-center gap-3 border-b border-white/5 px-4 py-3 text-xs transition last:border-0 hover:bg-white/[0.04]"
                    >
                        <div className="min-w-0">
                            <p className="truncate font-semibold text-white/80">{order.reference}</p>
                            <p className="truncate text-[10px] text-white/30">
                                {order.items?.[0]?.snapshot.photo_title ?? 'Custom piece'}
                            </p>
                        </div>
                        <div className="min-w-0">
                            <p className="truncate text-white/60">{order.user?.name ?? `User #${order.user_id}`}</p>
                            <p className="text-[10px] text-white/30">{formatDateTime(order.placed_at)}</p>
                        </div>
                        <p className="font-semibold text-white/80">{formatMoney(order.total_cents, order.currency)}</p>
                        <div className="flex items-center justify-end gap-2">
                            <span className="rounded-full bg-white/5 px-2 py-0.5 text-[10px] font-semibold capitalize text-white/50">
                                {order.status.replaceAll('_', ' ')}
                            </span>
                            <ArrowUpRight className="size-3.5 text-white/30" />
                        </div>
                    </Link>
                ))}

                {orders.data.length === 0 && (
                    <div className="px-6 py-16 text-center">
                        <Box className="mx-auto size-7 text-white/20" />
                        <p className="mt-3 text-xs text-white/40">No merchandise orders yet.</p>
                    </div>
                )}
            </div>

            <p className="mt-3 text-[11px] text-white/30">
                {orders.total} orders · page {orders.current_page} of {orders.last_page}
            </p>
        </AdminLayout>
    );
}
