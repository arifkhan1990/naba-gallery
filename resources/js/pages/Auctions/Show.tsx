import { useEffect, useState } from 'react';
import { Link, router, useForm } from '@inertiajs/react';
import {
    ArrowLeft,
    BadgeCheck,
    CalendarClock,
    Gavel,
    Loader2,
    ShieldCheck,
    Timer,
    TrendingUp,
    Trophy,
} from 'lucide-react';

import Layout from '../../components/Layout';
import type { Auction, AuctionSummary, Bid, Exhibition, MoneySettings, Photo, UserSummary } from '../../types';
import { formatDateTime, formatMoney, formatMoneyBoth, timeLeft } from '../../lib/utils';

interface Props {
    auction: Auction;
    summary: AuctionSummary;
    photo: Photo;
    seller: UserSummary;
    exhibition: Exhibition | null;
    bids: Bid[];
    viewer: number | null;
    is_seller: boolean;
    is_winner: boolean;
    can_bid: boolean;
    available_cents: number | null;
    viewer_hold_cents: number;
    minimum_bid_cents: number;
    money: MoneySettings;
}

export default function AuctionShow({
    auction,
    summary,
    photo,
    seller,
    exhibition,
    bids,
    viewer,
    is_seller,
    is_winner,
    can_bid,
    available_cents,
    viewer_hold_cents,
    minimum_bid_cents,
    money,
}: Props) {
    const [now, setNow] = useState(Date.now());
    const bid = useForm({ amount: String(Math.ceil(minimum_bid_cents / 100)) });
    const endsAt = new Date(auction.ends_at).getTime();
    const startsAt = new Date(auction.starts_at).getTime();
    const acceptingBids = can_bid && endsAt > now && startsAt <= now;
    const current = auction.current_bid_cents;
    const availableForBid = available_cents == null ? null : available_cents + viewer_hold_cents;

    useEffect(() => {
        const timer = window.setInterval(() => setNow(Date.now()), 1000);
        return () => window.clearInterval(timer);
    }, []);

    useEffect(() => {
        if (!['scheduled', 'live'].includes(auction.status)) return;

        const poll = window.setInterval(() => {
            router.reload({
                only: [
                    'auction',
                    'bids',
                    'can_bid',
                    'minimum_bid_cents',
                    'available_cents',
                    'viewer_hold_cents',
                    'is_winner',
                ],
            });
        }, 12_000);

        return () => window.clearInterval(poll);
    }, [auction.status]);

    function submitBid(event: React.FormEvent) {
        event.preventDefault();
        bid.post(`/auctions/${auction.id}/bids`, { preserveScroll: true });
    }

    return (
        <Layout wide>
            <div className="mx-auto w-full max-w-[1600px] px-4 py-8 sm:px-6 lg:px-8">
                <div className="flex flex-wrap items-center gap-2 text-xs text-muted">
                    <Link
                        href={exhibition ? `/exhibitions/${exhibition.slug}` : '/studio'}
                        className="inline-flex items-center gap-1.5 transition hover:text-ink"
                    >
                        <ArrowLeft className="size-3.5" />
                        {exhibition ? exhibition.title : 'Studio'}
                    </Link>
                    <span className="text-line">/</span>
                    <span className="text-ink">Auction #{auction.id}</span>
                </div>

                <div className="mt-5 grid gap-8 lg:grid-cols-[minmax(0,1fr)_400px]">
                    <div>
                        <div className="overflow-hidden rounded-3xl border border-line bg-panel">
                            <Link href={`/photos/${photo.slug}`}>
                                <img
                                    src={`/images/${photo.storage_path}/large.jpg`}
                                    alt={photo.title}
                                    className="max-h-[72vh] w-full object-contain"
                                />
                            </Link>
                        </div>
                        <div className="mt-4 flex flex-wrap items-center gap-3 text-xs text-muted">
                            <span className="font-semibold uppercase tracking-[0.16em] text-ink">{photo.license}</span>
                            <span className="size-1 rounded-full bg-line" />
                            <span>Author: {photo.author}</span>
                            <span className="size-1 rounded-full bg-line" />
                            <Link
                                href={`/photos/${photo.slug}`}
                                className="underline decoration-line underline-offset-4 hover:text-ink"
                            >
                                Provenance & details
                            </Link>
                        </div>

                        <section className="mt-10">
                            <div className="flex items-center gap-2">
                                <TrendingUp className="size-4 text-accent" />
                                <h2 className="font-display text-3xl tracking-tight">Bid history</h2>
                            </div>
                            {bids.length === 0 ? (
                                <div className="mt-4 rounded-2xl border border-dashed border-line bg-surface px-5 py-10 text-center text-sm text-muted">
                                    No bids yet. The opening bid is{' '}
                                    {formatMoneyBoth(auction.starting_bid_cents, auction.currency, money.usd_rate)}.
                                </div>
                            ) : (
                                <div className="mt-4 divide-y divide-line rounded-2xl border border-line bg-surface">
                                    {bids.map((entry, index) => (
                                        <div
                                            key={entry.id}
                                            className="flex items-center justify-between gap-4 px-4 py-3"
                                        >
                                            <div className="flex items-center gap-3">
                                                <span
                                                    className={`flex size-7 items-center justify-center rounded-full text-[10px] font-bold ${index === 0 ? 'bg-accent text-accent-ink' : 'bg-panel text-muted'}`}
                                                >
                                                    {index === 0 ? <Trophy className="size-3.5" /> : index + 1}
                                                </span>
                                                <div>
                                                    <p className="text-sm font-medium">
                                                        {entry.user?.name ??
                                                            (entry.user_id === viewer
                                                                ? 'You'
                                                                : `Bidder #${entry.user_id}`)}
                                                    </p>
                                                    <p className="text-[10px] uppercase tracking-[0.14em] text-muted">
                                                        {entry.status} · {formatDateTime(entry.created_at)}
                                                    </p>
                                                </div>
                                            </div>
                                            <p className="font-display text-xl tabular-nums">
                                                {formatMoneyBoth(entry.amount_cents, auction.currency, money.usd_rate)}
                                            </p>
                                        </div>
                                    ))}
                                </div>
                            )}
                        </section>
                    </div>

                    <aside className="lg:sticky lg:top-24 lg:self-start">
                        <div className="rounded-3xl border border-line bg-surface p-5">
                            <div className="flex items-center justify-between gap-2">
                                <span className="rounded-full bg-panel px-2.5 py-1 text-[10px] font-semibold uppercase tracking-wide text-muted">
                                    {auction.status}
                                </span>
                                {auction.reserve_price_cents && (
                                    <span className="text-[10px] font-semibold uppercase tracking-wide text-muted">
                                        Reserve {formatMoney(auction.reserve_price_cents, auction.currency)}
                                    </span>
                                )}
                            </div>

                            <h1 className="mt-3 font-display text-4xl leading-[1.05] tracking-tight">{photo.title}</h1>
                            <p className="mt-2 text-xs text-muted">
                                Offered by <span className="font-semibold text-ink">{seller.name}</span>
                                {exhibition ? ' in this room' : ''}
                            </p>

                            <div className="mt-5 grid grid-cols-2 gap-3">
                                <div className="rounded-2xl border border-line bg-canvas p-3">
                                    <p className="text-[9px] font-semibold uppercase tracking-[0.16em] text-muted">
                                        Current bid
                                    </p>
                                    <p className="mt-1.5 font-display text-2xl tabular-nums">
                                        {current ? formatMoney(current, auction.currency) : '—'}
                                    </p>
                                    {current && (
                                        <p className="text-[10px] text-muted">
                                            {formatMoneyBoth(current, auction.currency, money.usd_rate)}
                                        </p>
                                    )}
                                    <p className="mt-1 text-[10px] text-muted">
                                        {summary.bid_count} bid{summary.bid_count === 1 ? '' : 's'} ·{' '}
                                        {summary.bidder_count} bidder{summary.bidder_count === 1 ? '' : 's'}
                                    </p>
                                    {summary.top_bidder_name && (
                                        <p className="mt-0.5 truncate text-[10px] font-medium text-muted">
                                            {summary.top_bidder_is_viewer ? (
                                                <span className="text-emerald-600 dark:text-emerald-400">
                                                    You are on top
                                                </span>
                                            ) : (
                                                <>Top: {summary.top_bidder_name}</>
                                            )}
                                        </p>
                                    )}
                                </div>
                                <div className="rounded-2xl border border-line bg-canvas p-3">
                                    <p className="flex items-center gap-1 text-[9px] font-semibold uppercase tracking-[0.16em] text-muted">
                                        <Timer className="size-3" />
                                        {endsAt > now ? 'Closes in' : 'Closed'}
                                    </p>
                                    <p className="mt-1.5 font-display text-2xl tabular-nums">
                                        {endsAt > now ? timeLeft(auction.ends_at, now) : 'Ended'}
                                    </p>
                                    {auction.extension_count > 0 && (
                                        <p className="text-[10px] text-accent">
                                            Extended {auction.extension_count}× by late bids
                                        </p>
                                    )}
                                </div>
                            </div>

                            <div className="mt-3 flex items-center gap-1.5 text-[11px] text-muted">
                                <CalendarClock className="size-3.5" />
                                {formatDateTime(auction.starts_at)} → {formatDateTime(auction.ends_at)}
                            </div>

                            {is_winner && (
                                <div className="mt-4 flex items-start gap-2 rounded-2xl border border-emerald-300/40 bg-emerald-50 p-3 text-xs text-emerald-800 dark:bg-emerald-950/30 dark:text-emerald-200">
                                    <Trophy className="mt-0.5 size-4 shrink-0" />
                                    You won this auction. Ownership has moved to your account; resale and exhibition
                                    rights are yours.
                                </div>
                            )}

                            {!is_seller && acceptingBids && summary.viewer_outbid && (
                                <div className="mt-4 rounded-2xl border border-red-300/40 bg-red-50 p-3 text-xs text-red-700 dark:bg-red-950/30 dark:text-red-300">
                                    You were outbid. Your last bid was{' '}
                                    {summary.viewer_bid_cents
                                        ? formatMoney(summary.viewer_bid_cents, auction.currency)
                                        : 'released'}
                                    . Raise it to take the lead back.
                                </div>
                            )}

                            {!is_seller && summary.viewer_is_highest && (
                                <div className="mt-4 rounded-2xl border border-emerald-300/40 bg-emerald-50 p-3 text-xs text-emerald-800 dark:bg-emerald-950/30 dark:text-emerald-200">
                                    You are the highest bidder at{' '}
                                    {formatMoney(summary.viewer_bid_cents ?? current ?? 0, auction.currency)}.
                                </div>
                            )}

                            {is_seller ? (
                                <div className="mt-5 rounded-2xl border border-line bg-panel/60 p-4 text-xs leading-relaxed text-muted">
                                    This is your auction.{' '}
                                    {current
                                        ? `The current bid is ${formatMoney(current, auction.currency)}.`
                                        : 'Waiting for the first bid.'}{' '}
                                    The winning bid is settled automatically when the clock stops.
                                </div>
                            ) : acceptingBids ? (
                                <form key={minimum_bid_cents} onSubmit={submitBid} className="mt-5">
                                    <label className="text-[11px] font-semibold text-muted">
                                        Your bid (BDT) · next minimum {formatMoney(minimum_bid_cents, auction.currency)}
                                    </label>
                                    <div className="mt-1.5 flex gap-2">
                                        <input
                                            value={bid.data.amount}
                                            onChange={(event) => bid.setData('amount', event.target.value)}
                                            inputMode="numeric"
                                            className="h-11 min-w-0 flex-1 rounded-xl border border-line bg-canvas px-3.5 font-display text-xl outline-none focus:border-accent"
                                        />
                                        <button
                                            type="submit"
                                            disabled={bid.processing}
                                            className="inline-flex h-11 items-center gap-1.5 rounded-xl bg-accent px-4 text-sm font-semibold text-accent-ink transition hover:bg-ink hover:text-canvas disabled:opacity-50"
                                        >
                                            {bid.processing ? (
                                                <Loader2 className="size-4 animate-spin" />
                                            ) : (
                                                <Gavel className="size-4" />
                                            )}
                                            Bid
                                        </button>
                                    </div>
                                    {bid.errors.amount && (
                                        <p className="mt-1.5 text-xs text-red-500">{bid.errors.amount}</p>
                                    )}
                                    <p className="mt-2 text-[11px] text-muted">
                                        Available for this bid:{' '}
                                        {availableForBid == null
                                            ? '—'
                                            : formatMoneyBoth(availableForBid, auction.currency, money.usd_rate)}
                                        {viewer_hold_cents > 0 && ' (your current hold is released first)'}
                                    </p>
                                    {availableForBid != null && availableForBid < minimum_bid_cents && (
                                        <Link
                                            href="/studio/wallet"
                                            className="mt-2 inline-flex text-[11px] font-semibold text-accent"
                                        >
                                            Add funds to your wallet →
                                        </Link>
                                    )}
                                </form>
                            ) : (
                                <div className="mt-5 rounded-2xl border border-line bg-panel/60 p-4 text-xs leading-relaxed text-muted">
                                    {!viewer
                                        ? 'Sign in to bid on this photograph.'
                                        : startsAt > now
                                          ? 'Bidding has not opened yet.'
                                          : auction.status === 'settled'
                                            ? 'This auction has settled.'
                                            : auction.status === 'cancelled'
                                              ? 'This auction was cancelled.'
                                              : 'Bidding has closed. Settlement runs automatically every minute.'}
                                    {!viewer && (
                                        <Link href="/login" className="mt-2 block font-semibold text-accent">
                                            Sign in with a one-time code →
                                        </Link>
                                    )}
                                </div>
                            )}

                            <div className="mt-5 rounded-2xl border border-line bg-canvas p-4 text-[11px] leading-relaxed text-muted">
                                <p className="flex items-center gap-1.5 font-semibold text-ink">
                                    <ShieldCheck className="size-3.5 text-accent" />
                                    What transfers
                                </p>
                                <p className="mt-1.5">
                                    Ownership and the rights to exhibit, resell, and license the work transfer to the
                                    winner. Authorship and credit remain with {photo.author}.
                                </p>
                            </div>
                        </div>

                        <div className="mt-3 flex items-center justify-between rounded-2xl border border-line bg-surface px-4 py-3 text-xs">
                            <span className="flex items-center gap-1.5 text-muted">
                                <BadgeCheck className="size-3.5 text-accent" />
                                Platform fee
                            </span>
                            <span className="font-semibold">{auction.fee_percent}% of the final sale</span>
                        </div>
                    </aside>
                </div>
            </div>
        </Layout>
    );
}
