import { Link, router } from '@inertiajs/react';
import { ArrowUpRight, Check, Landmark, X } from 'lucide-react';

import AdminLayout from '../../../components/admin/AdminLayout';
import type { PayoutRequest } from '../../../types';
import { formatDateTime, formatMoney, payoutStatusLabel } from '../../../lib/utils';

interface Props {
    pending: PayoutRequest[];
    recent: PayoutRequest[];
}

export default function AdminPayoutsIndex({ pending, recent }: Props) {
    function process(request: PayoutRequest, status: 'paid' | 'rejected') {
        let note = '';

        if (status === 'rejected') {
            note = window.prompt('Reason for rejecting this payout?') ?? '';
            if (!note) return;
        } else if (!window.confirm(`Mark ${formatMoney(request.amount_cents, request.currency)} as paid?`)) {
            return;
        }

        router.patch(`/admin/payouts/${request.id}`, { status, admin_note: note }, { preserveScroll: true });
    }

    return (
        <AdminLayout title="Payouts" subtitle="Review and settle seller withdrawals">
            <div className="grid gap-6 xl:grid-cols-2">
                <section className="rounded-2xl border border-white/10 bg-white/[0.03] p-5">
                    <div className="flex items-center gap-2">
                        <Landmark className="size-4 text-white/50" />
                        <h2 className="text-sm font-semibold">Pending requests</h2>
                        <span className="ml-auto rounded-full bg-amber-400/10 px-2 py-0.5 text-[10px] font-semibold text-amber-300">
                            {pending.length}
                        </span>
                    </div>

                    <div className="mt-4 space-y-2">
                        {pending.length === 0 ? (
                            <p className="rounded-xl border border-dashed border-white/10 px-4 py-10 text-center text-xs text-white/35">
                                No withdrawals waiting.
                            </p>
                        ) : (
                            pending.map((request) => (
                                <div key={request.id} className="rounded-xl border border-white/10 bg-black/20 p-4">
                                    <div className="flex items-start justify-between gap-3">
                                        <div>
                                            <p className="text-sm font-semibold">
                                                {formatMoney(request.amount_cents, request.currency)}
                                            </p>
                                            <p className="mt-1 text-[11px] text-white/40">
                                                {request.user?.name ?? `User #${request.user_id}`} · {request.method} ·{' '}
                                                {request.destination}
                                            </p>
                                            <p className="mt-0.5 text-[10px] text-white/30">
                                                {formatDateTime(request.requested_at)}
                                            </p>
                                        </div>
                                        <div className="flex shrink-0 gap-1">
                                            <button
                                                type="button"
                                                onClick={() => process(request, 'paid')}
                                                className="flex size-8 items-center justify-center rounded-full border border-white/10 text-emerald-300 transition hover:bg-emerald-400/10"
                                                aria-label="Mark paid"
                                            >
                                                <Check className="size-3.5" />
                                            </button>
                                            <button
                                                type="button"
                                                onClick={() => process(request, 'rejected')}
                                                className="flex size-8 items-center justify-center rounded-full border border-white/10 text-red-300 transition hover:bg-red-400/10"
                                                aria-label="Reject and refund"
                                            >
                                                <X className="size-3.5" />
                                            </button>
                                        </div>
                                    </div>
                                </div>
                            ))
                        )}
                    </div>
                </section>

                <section className="rounded-2xl border border-white/10 bg-white/[0.03] p-5">
                    <div className="flex items-center gap-2">
                        <ArrowUpRight className="size-4 text-white/50" />
                        <h2 className="text-sm font-semibold">Recently processed</h2>
                        <Link href="/admin" className="ml-auto text-[10px] text-white/35 hover:text-white">
                            Dashboard
                        </Link>
                    </div>

                    <div className="mt-4 space-y-2">
                        {recent.length === 0 ? (
                            <p className="rounded-xl border border-dashed border-white/10 px-4 py-10 text-center text-xs text-white/35">
                                Nothing processed yet.
                            </p>
                        ) : (
                            recent.map((request) => (
                                <div
                                    key={request.id}
                                    className="flex items-center justify-between gap-3 rounded-xl border border-white/10 px-4 py-3 text-xs"
                                >
                                    <div>
                                        <p className="font-medium">
                                            {formatMoney(request.amount_cents, request.currency)}
                                        </p>
                                        <p className="mt-0.5 text-[10px] text-white/35">
                                            {request.method} ·{' '}
                                            {formatDateTime(request.processed_at ?? request.requested_at)}
                                        </p>
                                    </div>
                                    <span className="rounded-full bg-white/5 px-2 py-1 text-[10px] font-semibold uppercase tracking-wide text-white/50">
                                        {payoutStatusLabel(request.status)}
                                    </span>
                                </div>
                            ))
                        )}
                    </div>
                </section>
            </div>
        </AdminLayout>
    );
}
