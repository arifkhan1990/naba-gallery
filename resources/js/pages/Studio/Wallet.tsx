import { useState } from 'react';
import { Link, useForm } from '@inertiajs/react';
import {
    ArrowDownLeft,
    ArrowUpRight,
    Banknote,
    CreditCard,
    Loader2,
    ShieldCheck,
    Wallet as WalletIcon,
} from 'lucide-react';

import Layout from '../../components/Layout';
import Pagination from '../../components/Pagination';
import Select from '../../components/ui/Select';
import type {
    MoneySettings,
    Paginator,
    PaymentIntent,
    PaymentProviderOption,
    PayoutRequest,
    WalletSummary,
    WalletTransaction,
} from '../../types';
import {
    formatDateTime,
    formatMoney,
    formatMoneyBoth,
    paymentProviderLabel,
    paymentStatusLabel,
    payoutStatusLabel,
} from '../../lib/utils';

interface Props {
    wallet: WalletSummary;
    transactions: Paginator<WalletTransaction>;
    payouts: PayoutRequest[];
    payment_intents: PaymentIntent[];
    payment_providers: PaymentProviderOption[];
    money: MoneySettings;
}

export default function StudioWallet({
    wallet,
    transactions,
    payouts,
    payment_intents,
    payment_providers,
    money,
}: Props) {
    const [showPayout, setShowPayout] = useState(false);
    const demo = useForm({ amount: '1000' });
    const gateway = useForm({
        provider: payment_providers[0]?.value ?? 'bkash',
        amount: '500',
    });
    const payout = useForm({ amount: '', method: 'bkash', destination: '' });
    const selectedProvider = payment_providers.find((provider) => provider.value === gateway.data.provider);

    function submitDemo(event: React.FormEvent) {
        event.preventDefault();
        demo.post('/studio/wallet/top-up', { preserveScroll: true });
    }

    function submitGateway(event: React.FormEvent) {
        event.preventDefault();
        gateway.post('/studio/wallet/top-ups');
    }

    function submitPayout(event: React.FormEvent) {
        event.preventDefault();
        payout.post('/studio/wallet/payouts', {
            preserveScroll: true,
            onSuccess: () => {
                payout.reset();
                setShowPayout(false);
            },
        });
    }

    return (
        <Layout wide>
            <section className="mx-auto w-full max-w-[1200px] px-4 pb-16 pt-12 sm:px-6 lg:px-8 lg:pt-16">
                <div className="flex items-center gap-2 text-[10px] font-semibold uppercase tracking-[0.22em] text-muted">
                    <WalletIcon className="size-3.5 text-accent" />
                    Ledger
                </div>
                <h1 className="mt-3 font-display text-5xl tracking-tight sm:text-6xl">Wallet</h1>
                <p className="mt-3 max-w-2xl text-sm leading-relaxed text-muted">
                    Bids hold funds in escrow. When an auction settles, the winner pays from their held balance and the
                    seller receives the sale price minus the {money.platform_fee_percent}% platform fee. All amounts are
                    stored in {money.currency} minor units.
                </p>
                <Link
                    href="/studio/kyc"
                    className="mt-4 inline-flex h-9 items-center gap-2 rounded-full border border-line bg-surface px-4 text-xs font-semibold text-muted transition hover:border-ink/30 hover:text-ink"
                >
                    <ShieldCheck className="size-3.5 text-accent" />
                    Identity verification
                </Link>

                <div className="mt-8 grid gap-4 sm:grid-cols-3">
                    <Balance
                        label="Available"
                        value={wallet.available_cents}
                        currency={wallet.currency}
                        usdRate={money.usd_rate}
                    />
                    <Balance
                        label="Held for bids"
                        value={wallet.held_cents}
                        currency={wallet.currency}
                        usdRate={money.usd_rate}
                        muted
                    />
                    <Balance
                        label="Total balance"
                        value={wallet.balance_cents}
                        currency={wallet.currency}
                        usdRate={money.usd_rate}
                    />
                </div>

                <div className="mt-4 flex flex-wrap gap-2">
                    <button
                        type="button"
                        onClick={() => setShowPayout((open) => !open)}
                        className="inline-flex h-12 items-center gap-2 rounded-2xl border border-line bg-surface px-4 text-xs font-semibold transition hover:border-ink/30"
                    >
                        <Banknote className="size-4 text-accent" />
                        Request withdrawal
                    </button>
                    {money.demo_topups && (
                        <form
                            onSubmit={submitDemo}
                            className="flex items-center gap-2 rounded-2xl border border-line bg-surface p-2"
                        >
                            <input
                                value={demo.data.amount}
                                onChange={(event) => demo.setData('amount', event.target.value)}
                                inputMode="numeric"
                                className="h-9 w-28 rounded-xl border border-line bg-canvas px-3 text-sm outline-none focus:border-accent"
                                aria-label="Demo top-up amount in BDT"
                            />
                            <button
                                type="submit"
                                disabled={demo.processing}
                                className="inline-flex h-9 items-center gap-1.5 rounded-xl bg-ink px-3 text-xs font-semibold text-canvas transition hover:bg-accent hover:text-accent-ink disabled:opacity-50"
                            >
                                {demo.processing ? (
                                    <Loader2 className="size-3.5 animate-spin" />
                                ) : (
                                    <ArrowDownLeft className="size-3.5" />
                                )}
                                Demo funds
                            </button>
                        </form>
                    )}
                </div>

                {demo.errors.amount && <p className="mt-2 text-xs text-red-500">{demo.errors.amount}</p>}

                <div className="mt-6 rounded-2xl border border-line bg-surface p-4 sm:p-5">
                    <div className="flex items-center gap-2 text-[10px] font-semibold uppercase tracking-[0.18em] text-muted">
                        <CreditCard className="size-3.5 text-accent" />
                        Top up with a payment provider
                    </div>
                    <p className="mt-2 text-xs leading-relaxed text-muted">
                        Sandbox keys use the provider&apos;s test checkout. Without keys, the local sandbox checkout
                        simulates approval, failure, and cancellation so the full flow can be tested.
                    </p>
                    <form onSubmit={submitGateway} className="mt-4 grid gap-3 sm:grid-cols-[1.2fr_1fr_auto]">
                        <Field label="Provider" error={gateway.errors.provider}>
                            <Select
                                value={gateway.data.provider}
                                onChange={(value) => gateway.setData('provider', value as typeof gateway.data.provider)}
                                options={payment_providers.map((provider) => ({
                                    value: provider.value,
                                    label: provider.label,
                                }))}
                                disabled={payment_providers.length === 0}
                                placeholder="Choose a provider"
                                ariaLabel="Payment provider"
                                className="h-10 w-full rounded-xl border border-line bg-canvas px-3 text-sm outline-none focus-visible:border-accent"
                            />
                        </Field>
                        <Field label="Amount (BDT)" error={gateway.errors.amount}>
                            <input
                                value={gateway.data.amount}
                                onChange={(event) => gateway.setData('amount', event.target.value)}
                                inputMode="numeric"
                                className="h-10 w-full rounded-xl border border-line bg-canvas px-3 text-sm outline-none focus:border-accent"
                            />
                        </Field>
                        <button
                            type="submit"
                            disabled={gateway.processing || payment_providers.length === 0}
                            className="inline-flex h-10 items-center justify-center gap-2 self-end rounded-xl bg-accent px-4 text-xs font-semibold text-accent-ink transition hover:bg-ink hover:text-canvas disabled:opacity-50"
                        >
                            {gateway.processing ? (
                                <Loader2 className="size-3.5 animate-spin" />
                            ) : (
                                <CreditCard className="size-3.5" />
                            )}
                            Continue to checkout
                        </button>
                    </form>
                    {selectedProvider && (
                        <p className="mt-2 text-[10px] text-muted">
                            {selectedProvider.label} ·{' '}
                            {selectedProvider.configured
                                ? `${selectedProvider.mode} keys configured`
                                : selectedProvider.sandbox
                                  ? 'local sandbox (no keys)'
                                  : 'not configured'}
                        </p>
                    )}
                    {payment_providers.length === 0 && (
                        <p className="mt-2 text-xs text-red-500">No payment providers are enabled.</p>
                    )}
                </div>

                {showPayout && (
                    <form onSubmit={submitPayout} className="mt-4 rounded-2xl border border-line bg-surface p-4">
                        <div className="grid gap-3 sm:grid-cols-3">
                            <Field label="Amount (BDT)" error={payout.errors.amount}>
                                <input
                                    value={payout.data.amount}
                                    onChange={(event) => payout.setData('amount', event.target.value)}
                                    inputMode="numeric"
                                    placeholder={`${money.min_withdrawal_cents / 100}`}
                                    className="h-10 w-full rounded-xl border border-line bg-canvas px-3 text-sm outline-none focus:border-accent"
                                />
                            </Field>
                            <Field label="Method" error={payout.errors.method}>
                                <Select
                                    value={payout.data.method}
                                    onChange={(value) => payout.setData('method', value)}
                                    options={[
                                        { value: 'bkash', label: 'bKash' },
                                        { value: 'nagad', label: 'Nagad' },
                                        { value: 'bank', label: 'Bank transfer' },
                                    ]}
                                    ariaLabel="Payout method"
                                    className="h-10 w-full rounded-xl border border-line bg-canvas px-3 text-sm outline-none focus-visible:border-accent"
                                />
                            </Field>
                            <Field label="Destination" error={payout.errors.destination}>
                                <input
                                    value={payout.data.destination}
                                    onChange={(event) => payout.setData('destination', event.target.value)}
                                    placeholder="+8801… or account details"
                                    className="h-10 w-full rounded-xl border border-line bg-canvas px-3 text-sm outline-none focus:border-accent"
                                />
                            </Field>
                        </div>
                        <button
                            type="submit"
                            disabled={payout.processing}
                            className="mt-3 inline-flex h-9 items-center gap-2 rounded-xl bg-accent px-4 text-xs font-semibold text-accent-ink transition disabled:opacity-50"
                        >
                            {payout.processing ? (
                                <Loader2 className="size-3.5 animate-spin" />
                            ) : (
                                <ArrowUpRight className="size-3.5" />
                            )}
                            Submit request
                        </button>
                        <p className="mt-2 text-[11px] text-muted">
                            Funds leave your available balance immediately and are refunded if the payout is rejected.
                        </p>
                    </form>
                )}

                <div className="mt-10 grid gap-8 lg:grid-cols-[1.4fr_1fr]">
                    <section>
                        <h2 className="font-display text-3xl tracking-tight">Transactions</h2>
                        <div className="mt-4 divide-y divide-line overflow-hidden rounded-2xl border border-line bg-surface">
                            {transactions.data.length === 0 ? (
                                <p className="px-4 py-10 text-center text-sm text-muted">No transactions yet.</p>
                            ) : (
                                transactions.data.map((transaction) => (
                                    <div
                                        key={transaction.id}
                                        className="flex items-center justify-between gap-4 px-4 py-3"
                                    >
                                        <div className="min-w-0">
                                            <p className="truncate text-sm font-medium capitalize">
                                                {transaction.kind.replaceAll('_', ' ')}
                                            </p>
                                            <p className="truncate text-[11px] text-muted">
                                                {transaction.memo ?? formatDateTime(transaction.created_at)}
                                            </p>
                                        </div>
                                        <div className="text-right">
                                            <p
                                                className={`text-sm font-semibold tabular-nums ${transaction.amount_cents < 0 ? 'text-red-500' : 'text-emerald-600 dark:text-emerald-400'}`}
                                            >
                                                {transaction.amount_cents === 0
                                                    ? formatMoney(transaction.held_delta_cents, transaction.currency)
                                                    : formatMoney(transaction.amount_cents, transaction.currency)}
                                            </p>
                                            <p className="text-[10px] text-muted">
                                                balance {formatMoney(transaction.balance_after, transaction.currency)}
                                            </p>
                                        </div>
                                    </div>
                                ))
                            )}
                        </div>
                        <Pagination paginator={transactions} />
                    </section>

                    <section>
                        <h2 className="font-display text-3xl tracking-tight">Withdrawals</h2>
                        <div className="mt-4 space-y-2">
                            {payouts.length === 0 ? (
                                <div className="rounded-2xl border border-dashed border-line bg-surface px-4 py-10 text-center text-sm text-muted">
                                    No withdrawal requests.
                                </div>
                            ) : (
                                payouts.map((request) => (
                                    <div key={request.id} className="rounded-2xl border border-line bg-surface p-4">
                                        <div className="flex items-center justify-between gap-3">
                                            <p className="font-semibold">
                                                {formatMoney(request.amount_cents, request.currency)}
                                            </p>
                                            <span className="rounded-full bg-panel px-2.5 py-1 text-[10px] font-semibold uppercase tracking-wide text-muted">
                                                {payoutStatusLabel(request.status)}
                                            </span>
                                        </div>
                                        <p className="mt-2 text-xs text-muted">
                                            {request.method} · {request.destination}
                                        </p>
                                        <p className="mt-1 text-[10px] text-muted">
                                            {formatDateTime(request.requested_at)}
                                        </p>
                                        {request.admin_note && (
                                            <p className="mt-2 text-xs text-red-500">{request.admin_note}</p>
                                        )}
                                    </div>
                                ))
                            )}
                        </div>

                        <div className="mt-6 rounded-2xl border border-line bg-panel/50 p-4 text-xs leading-relaxed text-muted">
                            <div className="flex items-center gap-1.5 font-semibold text-ink">
                                <ShieldCheck className="size-3.5 text-accent" />
                                Escrow rules
                            </div>
                            <ul className="mt-2 list-disc space-y-1 pl-4">
                                <li>Every bid holds its full amount until it is outbid or the auction settles.</li>
                                <li>
                                    Winning funds are captured at settlement; the seller is credited the net amount.
                                </li>
                                <li>
                                    Authorship is never transferred. Only ownership, exhibition, and resale rights move.
                                </li>
                            </ul>
                        </div>
                    </section>
                </div>

                {payment_intents.length > 0 && (
                    <section className="mt-10">
                        <h2 className="font-display text-3xl tracking-tight">Top-up history</h2>
                        <div className="mt-4 divide-y divide-line overflow-hidden rounded-2xl border border-line bg-surface">
                            {payment_intents.map((intent) => (
                                <div key={intent.id} className="flex items-center justify-between gap-4 px-4 py-3">
                                    <div className="min-w-0">
                                        <p className="truncate text-sm font-medium">
                                            {paymentProviderLabel(intent.provider)} ·{' '}
                                            {formatMoney(intent.amount_cents, wallet.currency)}
                                        </p>
                                        <p className="truncate text-[11px] text-muted">
                                            {formatDateTime(intent.created_at)} · {intent.provider_currency}{' '}
                                            {formatMoney(intent.provider_amount_cents, intent.provider_currency)}
                                        </p>
                                    </div>
                                    <span className="shrink-0 rounded-full bg-panel px-2.5 py-1 text-[10px] font-semibold uppercase tracking-wide text-muted">
                                        {paymentStatusLabel(intent.status)}
                                    </span>
                                </div>
                            ))}
                        </div>
                    </section>
                )}
            </section>
        </Layout>
    );
}

function Balance({
    label,
    value,
    currency,
    usdRate,
    muted = false,
}: {
    label: string;
    value: number;
    currency: string;
    usdRate: number;
    muted?: boolean;
}) {
    return (
        <div className={`rounded-2xl border border-line p-4 ${muted ? 'bg-panel/60' : 'bg-surface'}`}>
            <p className="text-[10px] font-semibold uppercase tracking-[0.16em] text-muted">{label}</p>
            <p className="mt-3 font-display text-3xl tabular-nums">{formatMoneyBoth(value, currency, usdRate)}</p>
        </div>
    );
}

function Field({ label, error, children }: { label: string; error?: string; children: React.ReactNode }) {
    return (
        <div>
            <label className="text-[11px] font-semibold text-muted">{label}</label>
            <div className="mt-1">{children}</div>
            {error && <p className="mt-1 text-xs text-red-500">{error}</p>}
        </div>
    );
}
