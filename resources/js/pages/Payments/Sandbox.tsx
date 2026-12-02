import { Link, useForm } from '@inertiajs/react';
import { Check, CreditCard, Loader2, ShieldCheck, X } from 'lucide-react';

import Layout from '../../components/Layout';
import type { PaymentIntent } from '../../types';
import { formatMoney, paymentProviderLabel } from '../../lib/utils';

interface Props {
    intent: PaymentIntent;
}

export default function PaymentsSandbox({ intent }: Props) {
    const form = useForm({});

    function act(action: 'approve' | 'fail' | 'cancel') {
        form.post(`/payments/sandbox/${intent.reference}/${action}`);
    }

    return (
        <Layout>
            <div className="mx-auto flex w-full max-w-xl flex-col justify-center px-4 py-16 sm:px-6">
                <div className="rounded-3xl border border-line bg-surface p-6 shadow-[0_24px_80px_-40px_rgba(0,0,0,0.45)] sm:p-8">
                    <div className="flex items-center gap-2 text-[10px] font-semibold uppercase tracking-[0.18em] text-accent">
                        <ShieldCheck className="size-4" />
                        Local sandbox checkout
                    </div>
                    <h1 className="mt-3 font-display text-4xl tracking-tight">Approve test payment</h1>
                    <p className="mt-2 text-sm leading-relaxed text-muted">
                        This page stands in for the {paymentProviderLabel(intent.provider)} sandbox. No real money moves
                        and no provider credentials are needed. Add keys later to use the provider&apos;s own sandbox.
                    </p>

                    <div className="mt-6 rounded-2xl border border-line bg-canvas p-4">
                        <div className="flex items-center justify-between gap-3 text-sm">
                            <span className="text-muted">Wallet credit</span>
                            <span className="font-display text-2xl">{formatMoney(intent.amount_cents, 'BDT')}</span>
                        </div>
                        <div className="mt-2 flex items-center justify-between gap-3 text-xs text-muted">
                            <span>Provider charge</span>
                            <span>
                                {formatMoney(intent.provider_amount_cents, intent.provider_currency)}{' '}
                                {intent.provider_currency}
                            </span>
                        </div>
                        <div className="mt-2 flex items-center justify-between gap-3 text-xs text-muted">
                            <span>Reference</span>
                            <span className="font-mono text-[10px]">{intent.reference}</span>
                        </div>
                    </div>

                    <div className="mt-6 grid gap-2 sm:grid-cols-3">
                        <button
                            type="button"
                            onClick={() => act('approve')}
                            disabled={form.processing}
                            className="inline-flex h-10 items-center justify-center gap-2 rounded-xl bg-emerald-600 px-4 text-xs font-semibold text-white transition hover:bg-emerald-700 disabled:opacity-50"
                        >
                            {form.processing ? (
                                <Loader2 className="size-4 animate-spin" />
                            ) : (
                                <Check className="size-4" />
                            )}
                            Approve
                        </button>
                        <button
                            type="button"
                            onClick={() => act('fail')}
                            disabled={form.processing}
                            className="inline-flex h-10 items-center justify-center gap-2 rounded-xl border border-line px-4 text-xs font-semibold text-muted transition hover:border-red-300 hover:text-red-500 disabled:opacity-50"
                        >
                            <X className="size-4" />
                            Fail
                        </button>
                        <button
                            type="button"
                            onClick={() => act('cancel')}
                            disabled={form.processing}
                            className="inline-flex h-10 items-center justify-center gap-2 rounded-xl border border-line px-4 text-xs font-semibold text-muted transition hover:border-ink/30 hover:text-ink disabled:opacity-50"
                        >
                            Cancel
                        </button>
                    </div>

                    <div className="mt-6 flex items-center justify-center gap-1.5 text-[10px] text-muted">
                        <CreditCard className="size-3.5" />
                        {paymentProviderLabel(intent.provider)} · sandbox only
                    </div>

                    <Link href="/studio/wallet" className="mt-5 block text-center text-xs font-semibold text-accent">
                        Back to wallet
                    </Link>
                </div>
            </div>
        </Layout>
    );
}
