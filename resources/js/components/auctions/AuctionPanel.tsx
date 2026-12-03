import { Link, useForm } from '@inertiajs/react';
import { ArrowRight, Gavel, Loader2, Timer, TrendingUp, Trophy } from 'lucide-react';

import type { AuctionSummary, MoneySettings } from '../../types';
import { cn, formatMoney, formatMoneyBoth } from '../../lib/utils';
import Countdown from '../exhibitions/Countdown';

interface Props {
    auction: AuctionSummary;
    money: MoneySettings;
    viewer: number | null;
    compact?: boolean;
}

export default function AuctionPanel({ auction, money, viewer, compact = false }: Props) {
    const bid = useForm({ amount: String(Math.ceil(auction.minimum_bid_cents / 100)) });
    const closed = new Date(auction.ends_at).getTime() <= Date.now();
    const finished = closed || ['ended', 'settled', 'cancelled'].includes(auction.status);
    const scheduled = new Date(auction.starts_at).getTime() > Date.now();
    const isSeller = viewer != null && auction.seller_id === viewer;
    const canBid = auction.viewer_can_bid && !finished && !scheduled;

    function submitBid(event: React.FormEvent) {
        event.preventDefault();
        bid.post(`/auctions/${auction.id}/bids`, { preserveScroll: true });
    }

    return (
        <div className={cn('rounded-2xl border border-line bg-canvas/70', compact ? 'p-3' : 'p-4')}>
            <div className="flex flex-wrap items-center justify-between gap-2">
                <span className="inline-flex items-center gap-1.5 text-[10px] font-semibold uppercase tracking-[0.16em] text-accent">
                    <Gavel className="size-3.5" />
                    {scheduled ? 'Auction opens soon' : finished ? 'Bidding closed' : 'Live auction'}
                </span>
                <span className="inline-flex items-center gap-1 text-[10px] text-muted">
                    <Timer className="size-3" />
                    {finished ? (
                        auction.status === 'cancelled' ? (
                            'Auction cancelled'
                        ) : (
                            'Awaiting settlement'
                        )
                    ) : (
                        <Countdown
                            to={auction.ends_at}
                            prefix={scheduled ? 'starts in ' : 'ends in '}
                            endedLabel="closing"
                        />
                    )}
                </span>
            </div>

            <div className="mt-3 flex items-end justify-between gap-3">
                <div>
                    <p className="text-[9px] font-semibold uppercase tracking-[0.16em] text-muted">
                        {auction.current_bid_cents == null ? 'Opening bid' : 'Current bid'}
                    </p>
                    <p className="font-display text-2xl leading-tight tabular-nums">
                        {formatMoney(auction.current_bid_cents ?? auction.starting_bid_cents, auction.currency)}
                    </p>
                    <p className="text-[10px] text-muted">
                        {formatMoneyBoth(
                            auction.current_bid_cents ?? auction.starting_bid_cents,
                            auction.currency,
                            money.usd_rate,
                        )}
                    </p>
                </div>
                <div className="text-right text-[10px] leading-relaxed text-muted">
                    <p className="inline-flex items-center gap-1">
                        <TrendingUp className="size-3" />
                        {auction.bid_count} bid{auction.bid_count === 1 ? '' : 's'}
                    </p>
                    <p>
                        {auction.bidder_count} bidder{auction.bidder_count === 1 ? '' : 's'}
                    </p>
                </div>
            </div>

            {auction.top_bidder_name && (
                <p className="mt-2 flex items-center gap-1 text-[11px] text-muted">
                    <Trophy className="size-3 text-accent" />
                    {auction.top_bidder_is_viewer ? (
                        <span className="font-semibold text-emerald-600 dark:text-emerald-400">
                            You are the highest bidder
                        </span>
                    ) : (
                        <>
                            Top bidder <span className="font-semibold text-ink">{auction.top_bidder_name}</span>
                        </>
                    )}
                </p>
            )}

            {viewer != null && auction.viewer_outbid && !finished && (
                <p className="mt-2 rounded-xl border border-red-300/40 bg-red-50 px-3 py-2 text-[11px] font-medium text-red-700 dark:bg-red-950/30 dark:text-red-300">
                    You have been outbid. Raise your bid to take the lead back.
                </p>
            )}

            {viewer == null ? (
                <Link href="/login" className="mt-3 inline-flex text-[11px] font-semibold text-accent">
                    Sign in to bid →
                </Link>
            ) : canBid ? (
                <form onSubmit={submitBid} className="mt-3">
                    <div className="flex gap-2">
                        <input
                            value={bid.data.amount}
                            onChange={(event) => bid.setData('amount', event.target.value)}
                            inputMode="numeric"
                            aria-label="Bid amount in BDT"
                            className="h-9 min-w-0 flex-1 rounded-xl border border-line bg-surface px-3 font-display text-lg outline-none focus:border-accent"
                        />
                        <button
                            type="submit"
                            disabled={bid.processing}
                            className="inline-flex h-9 shrink-0 items-center gap-1.5 rounded-xl bg-accent px-3 text-[11px] font-semibold text-accent-ink transition hover:bg-ink hover:text-canvas disabled:opacity-50"
                        >
                            {bid.processing ? (
                                <Loader2 className="size-3.5 animate-spin" />
                            ) : (
                                <Gavel className="size-3.5" />
                            )}
                            Bid
                        </button>
                    </div>
                    <p className="mt-1.5 text-[10px] text-muted">
                        Next minimum {formatMoney(auction.minimum_bid_cents, auction.currency)}
                    </p>
                    {bid.errors.amount && <p className="mt-1 text-[11px] text-red-500">{bid.errors.amount}</p>}
                </form>
            ) : (
                <p className="mt-3 text-[11px] text-muted">
                    {isSeller
                        ? 'This is your auction. Bids and the winning amount appear here as they arrive.'
                        : scheduled
                          ? 'Bidding has not opened yet.'
                          : finished
                            ? 'Bidding has closed. The winner is settled automatically.'
                            : 'This auction is not accepting new bids.'}
                </p>
            )}

            <Link
                href={`/auctions/${auction.id}`}
                className="mt-3 inline-flex items-center gap-1 text-[11px] font-semibold text-muted transition hover:text-ink"
            >
                Open auction room
                <ArrowRight className="size-3" />
            </Link>
        </div>
    );
}
