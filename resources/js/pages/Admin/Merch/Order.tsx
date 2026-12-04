import { Link, router, useForm } from '@inertiajs/react';
import { ArrowLeft, Download, Loader2, Package, Printer } from 'lucide-react';

import AdminLayout from '../../../components/admin/AdminLayout';
import type { MerchOrder, MerchRoyalty, MerchVendor } from '../../../types';
import { formatDateTime, formatMoney } from '../../../lib/utils';

interface Financials {
    subtotal_cents: number;
    cost_cents: number;
    royalty_cents: number;
    platform_fee_cents: number;
    shipping_cents: number;
    total_cents: number;
    charge_cents: number;
    charge_currency: string;
    currency: string;
}

interface Props {
    order: MerchOrder;
    royalties: MerchRoyalty[];
    financials: Financials;
    vendors: MerchVendor[];
}

export default function AdminMerchOrder({ order, royalties, financials, vendors }: Props) {
    const form = useForm({
        status: order.status === 'paid' ? 'in_production' : order.status === 'in_production' ? 'shipped' : 'delivered',
        courier: order.courier ?? '',
        tracking_number: order.tracking_number ?? '',
        tracking_url: order.tracking_url ?? '',
        vendor_id: order.vendor_id ? String(order.vendor_id) : '',
        payment_collected: false,
    });

    function submit(event: React.FormEvent) {
        event.preventDefault();
        form.patch(`/admin/merch/orders/${order.id}`, { preserveScroll: true });
    }

    return (
        <AdminLayout
            title={`Order ${order.reference}`}
            subtitle={`${order.region === 'bd' ? 'Bangladesh' : 'International'} · ${order.currency}`}
        >
            <div className="flex items-center justify-between">
                <Link
                    href="/admin/merch/orders"
                    className="inline-flex items-center gap-1.5 text-[11px] text-white/40 transition hover:text-white"
                >
                    <ArrowLeft className="size-3.5" />
                    Orders
                </Link>
                <div className="flex items-center gap-2">
                    {order.fulfillments?.some((fulfillment) => fulfillment.provider !== 'local_vendor') && (
                        <button
                            type="button"
                            onClick={() => router.post(`/admin/merch/orders/${order.id}/submit`)}
                            className="inline-flex h-8 items-center gap-1.5 rounded-full border border-white/15 px-3 text-[11px] font-semibold text-white/70 transition hover:border-white/30 hover:text-white"
                        >
                            Submit to partner
                        </button>
                    )}
                    <a
                        href={`/merch/orders/${order.reference}/invoice`}
                        target="_blank"
                        className="inline-flex h-8 items-center gap-1.5 rounded-full border border-white/15 px-3 text-[11px] font-semibold text-white/70 transition hover:border-white/30 hover:text-white"
                    >
                        Invoice
                    </a>
                    <a
                        href={`/admin/merch/orders/${order.id}/print-file`}
                        className="inline-flex h-8 items-center gap-1.5 rounded-full border border-white/15 px-3 text-[11px] font-semibold text-white/70 transition hover:border-white/30 hover:text-white"
                    >
                        <Download className="size-3.5" />
                        Print file
                    </a>
                </div>
            </div>

            <div className="mt-4 grid gap-4 xl:grid-cols-[1.2fr_0.8fr]">
                <div className="space-y-4">
                    <section className="rounded-2xl border border-white/10 bg-white/[0.03] p-5">
                        <div className="flex flex-wrap items-center justify-between gap-3">
                            <div>
                                <p className="text-[10px] uppercase tracking-[0.14em] text-white/30">Customer</p>
                                <p className="mt-1 text-sm font-semibold">{order.contact_name}</p>
                                <p className="text-[11px] text-white/40">{order.contact_phone}</p>
                                <p className="mt-1 text-[11px] text-white/40">
                                    {order.address_line}, {order.city}
                                    {order.postal_code ? `, ${order.postal_code}` : ''}, {order.country}
                                </p>
                                <p className="mt-1 text-[10px] text-white/30">
                                    {order.user?.name} · {order.user?.email}
                                </p>
                            </div>
                            <div className="rounded-xl bg-black/20 px-3 py-2 text-right">
                                <p className="text-[10px] text-white/30">Placed</p>
                                <p className="text-[11px] text-white/60">{formatDateTime(order.placed_at)}</p>
                                <p className="mt-1 text-[10px] text-white/30">Partner</p>
                                <p className="text-[11px] text-white/60">{order.vendor?.name ?? 'Unassigned'}</p>
                            </div>
                        </div>
                    </section>

                    {(order.items ?? []).map((item) => {
                        const snapshot = item.snapshot;
                        const preview = snapshot.preview_path
                            ? `/images/${snapshot.preview_path}`
                            : `/images/${snapshot.photo_storage_path}/thumb.jpg`;

                        return (
                            <section
                                key={item.id}
                                className="flex gap-4 rounded-2xl border border-white/10 bg-white/[0.03] p-4"
                            >
                                <div className="size-24 shrink-0 overflow-hidden rounded-xl bg-black/20">
                                    <img src={preview} alt="" className="h-full w-full object-cover" />
                                </div>
                                <div className="min-w-0 flex-1">
                                    <p className="text-[10px] uppercase tracking-[0.14em] text-white/30">
                                        {snapshot.product_name} · {snapshot.variant_name}
                                    </p>
                                    <p className="mt-1 font-display text-2xl tracking-tight text-white/90">
                                        {snapshot.photo_title}
                                    </p>
                                    <p className="mt-1 text-[11px] text-white/40">
                                        Qty {item.quantity} · {formatMoney(item.unit_price_cents, item.currency)} each ·
                                        royalty {snapshot.royalty_percent}%
                                    </p>
                                    <p className="mt-1 text-[10px] text-white/30">
                                        Print {snapshot.print_width / 100}% × {snapshot.print_height / 100}% · scale{' '}
                                        {snapshot.transform.scale.toFixed(2)} · rotate{' '}
                                        {snapshot.transform.rotation.toFixed(0)}°
                                    </p>
                                </div>
                            </section>
                        );
                    })}

                    <section className="rounded-2xl border border-white/10 bg-white/[0.03] p-5">
                        <h2 className="text-sm font-semibold">Royalty ledger</h2>
                        <div className="mt-3 space-y-2">
                            {royalties.map((royalty) => (
                                <div
                                    key={royalty.id}
                                    className="flex items-center justify-between rounded-xl bg-black/20 px-3 py-2 text-[11px]"
                                >
                                    <div>
                                        <p className="text-white/70">
                                            {royalty.owner?.name ?? `User #${royalty.owner_id}`}
                                        </p>
                                        <p className="text-[10px] text-white/30">
                                            {royalty.rate_percent}% · {royalty.status}
                                            {royalty.credited_at ? ` · ${formatDateTime(royalty.credited_at)}` : ''}
                                        </p>
                                    </div>
                                    <span className="font-semibold text-white/80">
                                        {formatMoney(royalty.amount_cents, royalty.currency)}
                                    </span>
                                </div>
                            ))}
                            {royalties.length === 0 && (
                                <p className="rounded-xl border border-dashed border-white/10 px-3 py-6 text-center text-[11px] text-white/30">
                                    No royalty is owed on this order.
                                </p>
                            )}
                        </div>
                    </section>
                </div>

                <aside className="space-y-4">
                    <section className="rounded-2xl border border-white/10 bg-white/[0.03] p-5">
                        <h2 className="text-sm font-semibold">Economics</h2>
                        <div className="mt-3 space-y-1.5 text-[11px]">
                            <Line
                                label="Customer paid"
                                value={formatMoney(financials.total_cents, financials.currency)}
                            />
                            <Line
                                label="Production cost"
                                value={formatMoney(financials.cost_cents, financials.currency)}
                            />
                            <Line
                                label="Artist royalty"
                                value={formatMoney(financials.royalty_cents, financials.currency)}
                            />
                            <Line
                                label="Shipping"
                                value={formatMoney(financials.shipping_cents, financials.currency)}
                            />
                            <div className="mt-2 flex items-center justify-between border-t border-white/10 pt-2 text-sm font-semibold">
                                <span>Platform margin</span>
                                <span className="text-emerald-400">
                                    {formatMoney(financials.platform_fee_cents, financials.currency)}
                                </span>
                            </div>
                        </div>
                    </section>

                    <form onSubmit={submit} className="rounded-2xl border border-white/10 bg-white/[0.03] p-5">
                        <h2 className="text-sm font-semibold">Move order</h2>
                        <select
                            value={form.data.vendor_id}
                            onChange={(event) => form.setData('vendor_id', event.target.value)}
                            className="admin-field mt-3"
                        >
                            <option value="">Unassigned / international partner</option>
                            {vendors.map((vendor) => (
                                <option key={vendor.id} value={vendor.id}>
                                    {vendor.name}
                                </option>
                            ))}
                        </select>
                        <select
                            value={form.data.status}
                            onChange={(event) => form.setData('status', event.target.value)}
                            className="admin-field mt-3"
                        >
                            <option value="in_production">In production</option>
                            <option value="shipped">Shipped</option>
                            <option value="delivered">Delivered</option>
                            <option value="cancelled">Cancel and refund</option>
                        </select>

                        {form.data.status === 'delivered' && order.payment_status === 'unpaid' && (
                            <label className="mt-2 flex items-center gap-2 rounded-xl border border-amber-400/25 bg-amber-400/5 px-3 py-2 text-[11px] text-amber-200">
                                <input
                                    type="checkbox"
                                    checked={form.data.payment_collected}
                                    onChange={(event) => form.setData('payment_collected', event.target.checked)}
                                    className="size-4 accent-[#f2b34b]"
                                />
                                Cash collected from the customer
                            </label>
                        )}

                        {form.data.status === 'shipped' && (
                            <div className="mt-2 grid gap-2">
                                <input
                                    value={form.data.courier}
                                    onChange={(event) => form.setData('courier', event.target.value)}
                                    className="admin-field"
                                    placeholder="Courier"
                                />
                                <input
                                    value={form.data.tracking_number}
                                    onChange={(event) => form.setData('tracking_number', event.target.value)}
                                    className="admin-field"
                                    placeholder="Tracking number"
                                />
                                <input
                                    value={form.data.tracking_url}
                                    onChange={(event) => form.setData('tracking_url', event.target.value)}
                                    className="admin-field"
                                    placeholder="Tracking URL"
                                />
                            </div>
                        )}

                        <button
                            type="submit"
                            disabled={form.processing}
                            className="mt-3 inline-flex h-9 w-full items-center justify-center gap-1.5 rounded-full bg-white text-[11px] font-semibold text-black transition hover:bg-[#f2b34b] disabled:opacity-50"
                        >
                            {form.processing ? (
                                <Loader2 className="size-3.5 animate-spin" />
                            ) : (
                                <Package className="size-3.5" />
                            )}
                            Update order
                        </button>
                    </form>

                    {(order.fulfillments ?? []).length > 0 && (
                        <div className="rounded-2xl border border-white/10 bg-white/[0.03] p-5 text-[11px]">
                            <h2 className="text-sm font-semibold">Partner status</h2>
                            <div className="mt-3 space-y-2">
                                {order.fulfillments?.map((fulfillment) => (
                                    <div key={fulfillment.id} className="rounded-xl bg-black/20 px-3 py-2">
                                        <div className="flex items-center justify-between gap-2">
                                            <span className="capitalize text-white/70">
                                                {fulfillment.provider.replaceAll('_', ' ')}
                                            </span>
                                            <span className="text-[10px] text-white/40">{fulfillment.status}</span>
                                        </div>
                                        {fulfillment.external_id && (
                                            <p className="mt-1 text-[10px] text-white/30">
                                                Partner id: {fulfillment.external_id}
                                            </p>
                                        )}
                                        {fulfillment.error && (
                                            <p className="mt-1 text-[10px] leading-relaxed text-red-300">
                                                {fulfillment.error}
                                            </p>
                                        )}
                                    </div>
                                ))}
                            </div>
                        </div>
                    )}

                    <div className="rounded-2xl border border-white/10 bg-white/[0.03] p-5 text-[11px] text-white/40">
                        <Printer className="mb-2 size-4 text-[#f2b34b]" />
                        When the order moves to shipped, pending royalties are credited to the rights holder's wallet
                        exactly once.
                    </div>
                </aside>
            </div>
        </AdminLayout>
    );
}

function Line({ label, value }: { label: string; value: string }) {
    return (
        <div className="flex items-center justify-between text-white/50">
            <span>{label}</span>
            <span className="text-white/75">{value}</span>
        </div>
    );
}
