import { Link, useForm } from '@inertiajs/react';
import { ArrowLeft, Download, Loader2, MapPin, Printer, Truck } from 'lucide-react';

import Layout from '../../../components/Layout';
import type { MerchOrder, MerchVendor } from '../../../types';
import { formatDateTime, formatMoney } from '../../../lib/utils';

interface Props {
    order: MerchOrder;
    vendor: MerchVendor;
}

export default function VendorOrderShow({ order, vendor }: Props) {
    const item = order.items?.[0];
    const snapshot = item?.snapshot;
    const preview = snapshot?.preview_path
        ? `/images/${snapshot.preview_path}`
        : snapshot
          ? `/images/${snapshot.photo_storage_path}/medium.jpg`
          : null;
    const form = useForm({
        status: order.status === 'paid' ? 'in_production' : order.status === 'in_production' ? 'shipped' : 'delivered',
        courier: order.courier ?? '',
        tracking_number: order.tracking_number ?? '',
        tracking_url: order.tracking_url ?? '',
        payment_collected: false,
    });

    function submit(event: React.FormEvent) {
        event.preventDefault();
        form.patch(`/vendor/orders/${order.reference}`, { preserveScroll: true });
    }

    return (
        <Layout>
            <div className="mx-auto w-full max-w-5xl px-4 py-10 sm:px-6 lg:py-14">
                <Link
                    href="/vendor/orders"
                    className="inline-flex items-center gap-1.5 text-xs text-muted transition hover:text-ink"
                >
                    <ArrowLeft className="size-3.5" />
                    Print queue
                </Link>

                <div className="mt-5 flex flex-wrap items-start justify-between gap-4">
                    <div>
                        <p className="text-[10px] font-semibold uppercase tracking-[0.2em] text-muted">
                            {vendor.name} · Order {order.reference}
                        </p>
                        <h1 className="mt-2 font-display text-5xl tracking-tight">Production sheet</h1>
                        <p className="mt-1 text-xs text-muted">Received {formatDateTime(order.placed_at)}</p>
                    </div>
                    <a
                        href={`/vendor/orders/${order.reference}/print-file`}
                        className="inline-flex h-10 items-center gap-2 rounded-full bg-ink px-5 text-sm font-semibold text-canvas transition hover:bg-accent hover:text-accent-ink"
                    >
                        <Download className="size-4" />
                        Download print file
                    </a>
                </div>

                <div className="mt-8 grid gap-6 lg:grid-cols-[1.1fr_0.9fr]">
                    <section className="rounded-3xl border border-line bg-surface p-5">
                        <div className="overflow-hidden rounded-2xl bg-panel">
                            {preview ? (
                                <img
                                    src={preview}
                                    alt={snapshot?.photo_title}
                                    className="aspect-square w-full object-cover"
                                />
                            ) : (
                                <div className="flex aspect-square items-center justify-center text-muted">
                                    <Printer className="size-8" />
                                </div>
                            )}
                        </div>
                        <div className="mt-4 flex items-start justify-between gap-4">
                            <div>
                                <p className="text-[10px] font-semibold uppercase tracking-[0.16em] text-muted">
                                    {snapshot?.product_name}
                                </p>
                                <h2 className="mt-1 font-display text-3xl tracking-tight">{snapshot?.photo_title}</h2>
                                <p className="mt-1 text-xs text-muted">
                                    {snapshot?.variant_name} · Qty {item?.quantity ?? 1}
                                </p>
                            </div>
                            <div className="rounded-2xl bg-panel px-3 py-2 text-right text-xs">
                                <p className="text-[9px] uppercase tracking-[0.14em] text-muted">Print area</p>
                                <p className="mt-0.5 font-semibold">
                                    {snapshot
                                        ? `${snapshot.print_width / 100}% × ${snapshot.print_height / 100}%`
                                        : '—'}
                                </p>
                            </div>
                        </div>
                        <p className="mt-3 text-[11px] leading-relaxed text-muted">
                            Crop: scale {snapshot?.transform.scale.toFixed(2)} · rotate{' '}
                            {snapshot?.transform.rotation.toFixed(0)}° · offset{' '}
                            {snapshot?.transform.offset_x.toFixed(2)}, {snapshot?.transform.offset_y.toFixed(2)}. The
                            downloaded PNG is already composed at print resolution.
                        </p>
                    </section>

                    <aside className="space-y-4">
                        <div className="rounded-3xl border border-line bg-surface p-5">
                            <div className="flex items-center gap-2 text-xs font-semibold">
                                <MapPin className="size-4 text-accent" />
                                Ship to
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
                                {order.notes && (
                                    <p className="mt-2 rounded-xl bg-panel px-3 py-2 text-[11px] italic">
                                        {order.notes}
                                    </p>
                                )}
                            </div>
                        </div>

                        <form onSubmit={submit} className="rounded-3xl border border-line bg-surface p-5">
                            <div className="flex items-center gap-2 text-xs font-semibold">
                                <Truck className="size-4 text-accent" />
                                Move the job
                            </div>
                            <label className="mt-3 block">
                                <span className="text-[10px] font-semibold uppercase tracking-[0.14em] text-muted">
                                    Stage
                                </span>
                                <select
                                    value={form.data.status}
                                    onChange={(event) => form.setData('status', event.target.value)}
                                    className="field mt-1.5"
                                >
                                    <option value="in_production">Start production</option>
                                    <option value="shipped">Hand to courier</option>
                                    <option value="delivered">Mark delivered</option>
                                </select>
                            </label>

                            {form.data.status === 'delivered' && order.payment_status === 'unpaid' && (
                                <label className="mt-3 flex items-center gap-2 rounded-xl border border-amber-500/30 bg-amber-500/5 px-3 py-2 text-[11px] text-amber-700 dark:text-amber-400">
                                    <input
                                        type="checkbox"
                                        checked={form.data.payment_collected}
                                        onChange={(event) => form.setData('payment_collected', event.target.checked)}
                                        className="size-4 accent-amber-500"
                                    />
                                    I collected the cash payment from the customer
                                </label>
                            )}

                            {form.data.status !== 'in_production' && (
                                <div className="mt-3 grid gap-2">
                                    <input
                                        value={form.data.courier}
                                        onChange={(event) => form.setData('courier', event.target.value)}
                                        className="field"
                                        placeholder="Courier (Pathao, Steadfast, DHL)"
                                    />
                                    <input
                                        value={form.data.tracking_number}
                                        onChange={(event) => form.setData('tracking_number', event.target.value)}
                                        className="field"
                                        placeholder="Tracking number"
                                    />
                                    <input
                                        value={form.data.tracking_url}
                                        onChange={(event) => form.setData('tracking_url', event.target.value)}
                                        className="field"
                                        placeholder="Tracking URL (optional)"
                                    />
                                </div>
                            )}

                            {Object.values(form.errors).length > 0 && (
                                <p className="mt-2 text-[11px] font-medium text-red-500">
                                    {Object.values(form.errors)[0]}
                                </p>
                            )}

                            <button
                                type="submit"
                                disabled={form.processing}
                                className="mt-3 inline-flex h-10 w-full items-center justify-center gap-2 rounded-full bg-ink text-xs font-semibold text-canvas transition hover:bg-accent hover:text-accent-ink disabled:opacity-50"
                            >
                                {form.processing && <Loader2 className="size-3.5 animate-spin" />}
                                Update order
                            </button>
                        </form>

                        <div className="rounded-3xl border border-line bg-panel/60 p-5 text-[11px] leading-relaxed text-muted">
                            <p className="font-semibold text-ink">Order total</p>
                            <p className="mt-1 text-sm font-semibold text-ink">
                                {formatMoney(order.total_cents, order.currency)}
                            </p>
                            <p className="mt-1 text-[10px] uppercase tracking-[0.12em] text-muted">
                                {order.payment_method === 'cod' ? 'Cash on delivery' : 'Paid by wallet'} ·{' '}
                                {order.payment_status}
                            </p>
                            <p className="mt-2">
                                Royalties are released to the rights holder when you mark this order shipped.
                            </p>
                        </div>
                    </aside>
                </div>
            </div>
        </Layout>
    );
}
