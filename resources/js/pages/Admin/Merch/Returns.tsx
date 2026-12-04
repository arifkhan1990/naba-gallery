import { useForm } from '@inertiajs/react';
import { Loader2, PackageCheck, RotateCcw } from 'lucide-react';

import AdminLayout from '../../../components/admin/AdminLayout';
import type { MerchReturn } from '../../../types';
import { formatDateTime, formatMoney } from '../../../lib/utils';

interface Props {
    pending: MerchReturn[];
    recent: MerchReturn[];
}

export default function AdminMerchReturns({ pending, recent }: Props) {
    return (
        <AdminLayout title="Merch returns" subtitle="Refunds, replacements, and post-delivery issues">
            <div className="grid gap-6 xl:grid-cols-[1.05fr_0.95fr]">
                <section>
                    <div className="flex items-center gap-2">
                        <RotateCcw className="size-4 text-white/50" />
                        <h2 className="text-sm font-semibold">Waiting for review</h2>
                        <span className="ml-auto rounded-full bg-amber-400/10 px-2 py-0.5 text-[10px] font-semibold text-amber-300">
                            {pending.length}
                        </span>
                    </div>

                    <div className="mt-4 space-y-3">
                        {pending.map((request) => (
                            <ReturnCard key={request.id} request={request} />
                        ))}
                        {pending.length === 0 && (
                            <p className="rounded-2xl border border-dashed border-white/10 px-4 py-12 text-center text-xs text-white/35">
                                No return requests waiting.
                            </p>
                        )}
                    </div>
                </section>

                <section>
                    <div className="flex items-center gap-2">
                        <PackageCheck className="size-4 text-white/50" />
                        <h2 className="text-sm font-semibold">Recently resolved</h2>
                    </div>
                    <div className="mt-4 space-y-2">
                        {recent.map((request) => (
                            <div
                                key={request.id}
                                className="rounded-2xl border border-white/10 bg-white/[0.03] p-4 text-xs"
                            >
                                <div className="flex items-center justify-between gap-3">
                                    <span className="font-semibold capitalize">
                                        {request.kind} · {request.status}
                                    </span>
                                    <span className="text-[10px] text-white/30">
                                        {formatDateTime(request.requested_at)}
                                    </span>
                                </div>
                                <p className="mt-1 text-[11px] text-white/40">
                                    {request.order?.reference} · {request.user?.name ?? `User #${request.user_id}`}
                                </p>
                                <p className="mt-1 line-clamp-2 text-[11px] text-white/50">{request.reason}</p>
                                {request.admin_note && (
                                    <p className="mt-2 rounded-lg bg-black/20 px-2 py-1 text-[10px] text-white/40">
                                        {request.admin_note}
                                    </p>
                                )}
                            </div>
                        ))}
                        {recent.length === 0 && (
                            <p className="rounded-2xl border border-dashed border-white/10 px-4 py-10 text-center text-xs text-white/30">
                                Nothing resolved yet.
                            </p>
                        )}
                    </div>
                </section>
            </div>
        </AdminLayout>
    );
}

function ReturnCard({ request }: { request: MerchReturn }) {
    const form = useForm({
        action: 'replacement',
        admin_note: '',
    });
    const order = request.order;

    function submit(event: React.FormEvent) {
        event.preventDefault();
        form.patch(`/admin/merch/returns/${request.id}`, { preserveScroll: true });
    }

    return (
        <form onSubmit={submit} className="rounded-2xl border border-white/10 bg-white/[0.03] p-4">
            <div className="flex flex-wrap items-start justify-between gap-2">
                <div>
                    <p className="text-[10px] uppercase tracking-[0.14em] text-white/30">
                        {order?.reference} · {request.kind}
                    </p>
                    <p className="mt-1 text-sm font-semibold">{request.user?.name ?? `User #${request.user_id}`}</p>
                    <p className="mt-1 text-[11px] text-white/40">
                        {order ? formatMoney(order.total_cents, order.currency) : '—'} ·{' '}
                        {order?.payment_method === 'cod' ? 'COD' : 'Wallet'} · {order?.payment_status}
                    </p>
                </div>
                <span className="rounded-full bg-amber-400/10 px-2 py-0.5 text-[10px] font-semibold text-amber-300">
                    {request.status}
                </span>
            </div>

            <p className="mt-3 rounded-xl bg-black/20 px-3 py-2 text-[11px] leading-relaxed text-white/60">
                {request.reason}
            </p>
            {request.evidence && <p className="mt-2 text-[10px] text-white/30">Evidence: {request.evidence}</p>}

            <div className="mt-3 grid gap-2 sm:grid-cols-[160px_1fr]">
                <select
                    value={form.data.action}
                    onChange={(event) => form.setData('action', event.target.value)}
                    className="admin-field"
                >
                    <option value="replacement">Approve replacement</option>
                    <option value="refund">Approve refund</option>
                    <option value="reject">Reject request</option>
                </select>
                <input
                    value={form.data.admin_note}
                    onChange={(event) => form.setData('admin_note', event.target.value)}
                    className="admin-field"
                    placeholder="Internal note / reason (required for rejection)"
                />
            </div>

            {order && (
                <p className="mt-2 text-[10px] text-white/30">
                    Refund amount: {formatMoney(order.charge_cents, order.charge_currency)} · Royalties will be
                    reversed.
                </p>
            )}

            {Object.values(form.errors).length > 0 && (
                <p className="mt-2 text-[11px] font-medium text-red-400">{Object.values(form.errors)[0]}</p>
            )}

            <button
                type="submit"
                disabled={form.processing}
                className="mt-3 inline-flex h-8 items-center gap-1.5 rounded-full bg-white px-3 text-[11px] font-semibold text-black transition hover:bg-[#f2b34b] disabled:opacity-50"
            >
                {form.processing && <Loader2 className="size-3.5 animate-spin" />}
                Apply decision
            </button>
        </form>
    );
}
