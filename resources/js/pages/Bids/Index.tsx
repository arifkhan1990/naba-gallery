import { Link } from '@inertiajs/react';
import { ArrowRight, Gavel, Timer, TrendingUp, Trophy } from 'lucide-react';

import Layout from '../../components/Layout';
import Countdown from '../../components/exhibitions/Countdown';
import type { BidCounts, BidRow, BidStanding } from '../../types';
import { formatDateTime, formatMoney } from '../../lib/utils';

interface Props {
    rows: BidRow[];
    counts: BidCounts;
}

const standingStyles: Record<BidStanding, { label: string; className: string }> = {
    winning: {
        label: 'Winning',
        className: 'bg-emerald-100 text-emerald-800 dark:bg-emerald-950/40 dark:text-emerald-300',
    },
    outbid: {
        label: 'Outbid',
        className: 'bg-red-100 text-red-700 dark:bg-red-950/40 dark:text-red-300',
    },
    leading: {
        label: 'Leading · settling',
        className: 'bg-amber-100 text-amber-800 dark:bg-amber-950/40 dark:text-amber-300',
    },
    won: {
        label: 'Won',
        className: 'bg-amber-100 text-amber-800 dark:bg-amber-950/40 dark:text-amber-300',
    },
    lost: {
        label: 'Lost',
        className: 'bg-panel text-muted',
    },
    void: {
        label: 'Void',
        className: 'bg-panel text-muted',
    },
};

export default function BidsIndex({ rows, counts }: Props) {
    return (
        <Layout wide>
            <section className="mx-auto w-full max-w-[1200px] px-4 pb-10 pt-12 sm:px-6 lg:px-8 lg:pt-16">
                <div className="flex flex-col justify-between gap-6 sm:flex-row sm:items-end">
                    <div>
                        <div className="flex items-center gap-2 text-[10px] font-semibold uppercase tracking-[0.22em] text-muted">
                            <Gavel className="size-3.5 text-accent" />
                            Collector desk
                        </div>
                        <h1 className="mt-3 font-display text-5xl tracking-tight sm:text-6xl">My bids</h1>
                        <p className="mt-3 max-w-xl text-sm leading-relaxed text-muted">
                            Every auction you have bid on, whether you are still winning, and the next amount needed to
                            take the lead back.
                        </p>
                    </div>
                    <Link
                        href="/exhibitions"
                        className="inline-flex h-10 w-fit items-center gap-2 rounded-full bg-ink px-4 text-sm font-semibold text-canvas transition hover:bg-accent hover:text-accent-ink"
                    >
                        Find live rooms
                        <ArrowRight className="size-4" />
                    </Link>
                </div>

                <div className="mt-7 grid grid-cols-3 gap-2">
                    <Summary icon={TrendingUp} label="Still winning" value={counts.winning} tone="text-emerald-600" />
                    <Summary icon={Gavel} label="Outbid" value={counts.outbid} tone="text-red-500" />
                    <Summary icon={Trophy} label="Won" value={counts.won} tone="text-amber-500" />
                </div>
            </section>

            <section className="mx-auto w-full max-w-[1200px] px-4 pb-20 sm:px-6 lg:px-8">
                {rows.length === 0 ? (
                    <div className="rounded-3xl border border-dashed border-line bg-surface px-6 py-20 text-center">
                        <Gavel className="mx-auto size-9 text-muted/30" />
                        <h2 className="mt-4 font-display text-3xl">No bids yet</h2>
                        <p className="mx-auto mt-2 max-w-md text-sm leading-relaxed text-muted">
                            Enter a live exhibition, open a photograph that is up for auction, and place your first bid.
                        </p>
                        <Link href="/exhibitions" className="mt-5 inline-flex text-sm font-semibold text-accent">
                            Browse exhibitions →
                        </Link>
                    </div>
                ) : (
                    <div className="space-y-3">
                        {rows.map((row) => {
                            const standing = standingStyles[row.state];
                            const open = row.auction_status === 'scheduled' || row.auction_status === 'live';
                            const ended = new Date(row.ends_at).getTime() <= Date.now();

                            return (
                                <article
                                    key={row.id}
                                    className="flex flex-col gap-4 rounded-2xl border border-line bg-surface p-3 sm:flex-row sm:items-center"
                                >
                                    <Link
                                        href={`/photos/${row.photo_slug}`}
                                        className="block w-full shrink-0 overflow-hidden rounded-xl bg-panel sm:w-36"
                                    >
                                        <img
                                            src={`/images/${row.storage_path}/medium.jpg`}
                                            alt={row.title}
                                            className="h-28 w-full object-cover sm:h-24"
                                        />
                                    </Link>

                                    <div className="min-w-0 flex-1">
                                        <div className="flex flex-wrap items-center gap-2">
                                            <span
                                                className={`rounded-full px-2 py-0.5 text-[10px] font-semibold uppercase tracking-wide ${standing.className}`}
                                            >
                                                {standing.label}
                                            </span>
                                            <span className="text-[10px] uppercase tracking-[0.14em] text-muted">
                                                {row.bid_count} bid{row.bid_count === 1 ? '' : 's'} · {row.bidder_count}{' '}
                                                bidder{row.bidder_count === 1 ? '' : 's'}
                                            </span>
                                        </div>
                                        <Link
                                            href={`/auctions/${row.auction_id}`}
                                            className="mt-1.5 block truncate font-display text-2xl tracking-tight transition hover:text-accent"
                                        >
                                            {row.title}
                                        </Link>
                                        <p className="text-[11px] text-muted">
                                            by {row.author} · offered by {row.seller_name}
                                        </p>
                                        <div className="mt-2 flex flex-wrap items-center gap-x-4 gap-y-1 text-[11px]">
                                            <span className="text-muted">
                                                Your bid{' '}
                                                <span className="font-semibold text-ink">
                                                    {formatMoney(row.my_bid_cents, row.currency)}
                                                </span>
                                            </span>
                                            <span className="text-muted">
                                                Current{' '}
                                                <span className="font-semibold text-ink">
                                                    {row.current_bid_cents == null
                                                        ? '—'
                                                        : formatMoney(row.current_bid_cents, row.currency)}
                                                </span>
                                            </span>
                                            {open && !ended && (
                                                <span className="inline-flex items-center gap-1 text-muted">
                                                    <Timer className="size-3" />
                                                    <Countdown
                                                        to={row.ends_at}
                                                        prefix="ends in "
                                                        endedLabel="closing"
                                                    />
                                                </span>
                                            )}
                                            {(!open || ended) && (
                                                <span className="text-muted">closed {formatDateTime(row.ends_at)}</span>
                                            )}
                                        </div>
                                    </div>

                                    <div className="flex shrink-0 flex-row items-center gap-2 sm:flex-col sm:items-end">
                                        {open && !ended && row.state !== 'winning' && row.state !== 'leading' && (
                                            <Link
                                                href={`/auctions/${row.auction_id}`}
                                                className="inline-flex h-9 items-center gap-1.5 rounded-full bg-accent px-4 text-xs font-semibold text-accent-ink transition hover:bg-ink hover:text-canvas"
                                            >
                                                Raise bid
                                                <span className="text-[10px] opacity-70">
                                                    {formatMoney(row.minimum_bid_cents, row.currency)}
                                                </span>
                                            </Link>
                                        )}
                                        <Link
                                            href={`/auctions/${row.auction_id}`}
                                            className="inline-flex h-9 items-center gap-1 rounded-full border border-line px-3 text-xs font-semibold text-muted transition hover:border-ink/30 hover:text-ink"
                                        >
                                            Auction room
                                        </Link>
                                    </div>
                                </article>
                            );
                        })}
                    </div>
                )}
            </section>
        </Layout>
    );
}

function Summary({
    icon: Icon,
    label,
    value,
    tone,
}: {
    icon: React.ComponentType<{ className?: string }>;
    label: string;
    value: number;
    tone: string;
}) {
    return (
        <div className="rounded-2xl border border-line bg-surface px-4 py-3">
            <p className="flex items-center gap-1.5 text-[10px] font-semibold uppercase tracking-[0.16em] text-muted">
                <Icon className={`size-3.5 ${tone}`} />
                {label}
            </p>
            <p className="mt-1 font-display text-3xl tabular-nums">{value}</p>
        </div>
    );
}
