import { Link } from '@inertiajs/react';
import {
    ArrowRight,
    Camera,
    Gavel,
    Images,
    Palette,
    Presentation,
    Sparkles,
    Users,
    Wallet as WalletIcon,
} from 'lucide-react';

import Layout from '../../components/Layout';
import type { Auction, MoneySettings, Photo, WalletSummary, WalletTransaction } from '../../types';
import { formatDateTime, formatMoneyBoth, photoAsset, timeLeft } from '../../lib/utils';

interface Stats {
    photos: number;
    collections: number;
    exhibitions: number;
    co_exhibitions: number;
    bids: number;
}

interface AuctionCard {
    id: number;
    photo_id: number;
    title: string;
    storage_path: string;
    status: Auction['status'];
    ends_at: string;
    current_bid_cents: number | null;
    currency: string;
}

interface InvitationCard {
    id: number;
    exhibition_id: number;
    exhibition_title: string;
    exhibition_slug: string;
    invite_token: string | null;
    invited_identifier: string | null;
    created_at: string;
}

interface Props {
    stats: Stats;
    wallet: WalletSummary;
    photos: Photo[];
    auctions: AuctionCard[];
    invitations: InvitationCard[];
    transactions: WalletTransaction[];
    money: MoneySettings;
}

export default function StudioDashboard({ stats, wallet, photos, auctions, invitations, transactions, money }: Props) {
    return (
        <Layout wide>
            <section className="mx-auto w-full max-w-[1600px] px-4 pb-10 pt-12 sm:px-6 lg:px-8 lg:pt-16">
                <div className="flex flex-col justify-between gap-6 lg:flex-row lg:items-end">
                    <div>
                        <div className="flex items-center gap-2 text-[10px] font-semibold uppercase tracking-[0.22em] text-muted">
                            <Sparkles className="size-3.5 text-accent" />
                            Your studio
                        </div>
                        <h1 className="mt-3 font-display text-5xl tracking-tight sm:text-6xl">Studio</h1>
                        <p className="mt-3 max-w-xl text-sm leading-relaxed text-muted">
                            Upload your photography, build rooms with other exhibitors, and sell ownership through timed
                            auctions. Attribution stays with the author; the owner controls the work.
                        </p>
                    </div>

                    <div className="flex flex-wrap gap-2">
                        <Link
                            href="/studio/photos"
                            className="inline-flex h-10 items-center gap-2 rounded-full bg-ink px-4 text-sm font-semibold text-canvas transition hover:bg-accent hover:text-accent-ink"
                        >
                            <Camera className="size-4" />
                            Upload photograph
                        </Link>
                        <Link
                            href="/exhibitions"
                            className="inline-flex h-10 items-center gap-2 rounded-full border border-line bg-surface px-4 text-sm font-semibold transition hover:border-ink/30"
                        >
                            <Presentation className="size-4" />
                            Exhibitions
                        </Link>
                        <Link
                            href="/studio/merch"
                            className="inline-flex h-10 items-center gap-2 rounded-full border border-line bg-surface px-4 text-sm font-semibold transition hover:border-ink/30"
                        >
                            <Palette className="size-4" />
                            Merch licensing
                        </Link>
                    </div>
                </div>

                <div className="mt-8 grid gap-4 lg:grid-cols-[1.3fr_1fr]">
                    <div className="rounded-3xl border border-line bg-gradient-to-br from-[#1c1712] to-[#33221a] p-6 text-[#f7f0e5] sm:p-8">
                        <div className="flex items-center gap-2 text-[10px] font-semibold uppercase tracking-[0.2em] text-white/50">
                            <WalletIcon className="size-3.5" />
                            Wallet
                        </div>
                        <p className="mt-4 font-display text-5xl tracking-tight">
                            {formatMoneyBoth(wallet.available_cents, wallet.currency, money.usd_rate)}
                        </p>
                        <p className="mt-2 text-xs text-white/55">
                            {formatMoneyBoth(wallet.held_cents, wallet.currency, money.usd_rate)} held for live bids
                        </p>
                        <div className="mt-6 flex flex-wrap gap-2">
                            <Link
                                href="/studio/wallet"
                                className="inline-flex h-9 items-center gap-2 rounded-full bg-white/10 px-4 text-xs font-semibold text-white transition hover:bg-white/20"
                            >
                                Open wallet
                                <ArrowRight className="size-3.5" />
                            </Link>
                            <Link
                                href="/auctions/create"
                                className="inline-flex h-9 items-center gap-2 rounded-full bg-[#f2b34b] px-4 text-xs font-semibold text-[#23190d] transition hover:bg-[#ffc96b]"
                            >
                                <Gavel className="size-3.5" />
                                Start an auction
                            </Link>
                        </div>
                    </div>

                    <div className="grid grid-cols-2 gap-3">
                        <Stat icon={Camera} label="Photographs" value={stats.photos} href="/studio/photos" />
                        <Stat icon={Images} label="Collections" value={stats.collections} href="/collections" />
                        <Stat
                            icon={Presentation}
                            label="Exhibitions"
                            value={stats.exhibitions + stats.co_exhibitions}
                            href="/exhibitions"
                        />
                        <Stat icon={Gavel} label="Bids placed" value={stats.bids} href="/my-bids" />
                    </div>
                </div>

                {invitations.length > 0 && (
                    <section className="mt-8 rounded-3xl border border-accent/30 bg-accent/5 p-5">
                        <div className="flex items-center gap-2 text-[10px] font-semibold uppercase tracking-[0.18em] text-accent">
                            <Users className="size-3.5" />
                            Exhibition invitations
                        </div>
                        <div className="mt-3 grid gap-2">
                            {invitations.map((invitation) => (
                                <Link
                                    key={invitation.id}
                                    href={
                                        invitation.invite_token
                                            ? `/exhibitions/invitations/${invitation.invite_token}`
                                            : `/exhibitions/${invitation.exhibition_slug}`
                                    }
                                    className="flex items-center justify-between gap-3 rounded-2xl border border-line bg-surface px-4 py-3 text-sm transition hover:border-accent/40"
                                >
                                    <span className="font-medium">{invitation.exhibition_title}</span>
                                    <span className="text-xs text-muted">
                                        {invitation.invite_token ? 'Review invitation →' : 'Open room →'}
                                    </span>
                                </Link>
                            ))}
                        </div>
                    </section>
                )}

                <div className="mt-8 grid gap-8 lg:grid-cols-2">
                    <section>
                        <div className="flex items-center justify-between">
                            <h2 className="font-display text-2xl tracking-tight">Recent photographs</h2>
                            <Link href="/studio/photos" className="text-xs font-semibold text-accent">
                                View all
                            </Link>
                        </div>
                        {photos.length === 0 ? (
                            <Empty
                                icon={Camera}
                                title="No photographs yet"
                                text="Upload your first photograph to start exhibiting and selling ownership."
                                href="/studio/photos"
                                cta="Upload a photograph"
                            />
                        ) : (
                            <div className="mt-4 grid grid-cols-3 gap-2">
                                {photos.map((photo) => (
                                    <Link
                                        key={photo.id}
                                        href={`/photos/${photo.slug}`}
                                        className="group overflow-hidden rounded-2xl border border-line bg-panel"
                                    >
                                        <img
                                            src={photoAsset(photo, 'thumb')}
                                            alt={photo.title}
                                            className="aspect-square w-full object-cover transition duration-500 group-hover:scale-[1.03]"
                                        />
                                    </Link>
                                ))}
                            </div>
                        )}
                    </section>

                    <section>
                        <div className="flex items-center justify-between">
                            <h2 className="font-display text-2xl tracking-tight">Live auctions</h2>
                            <Link href="/auctions/create" className="text-xs font-semibold text-accent">
                                New auction
                            </Link>
                        </div>
                        {auctions.length === 0 ? (
                            <Empty
                                icon={Gavel}
                                title="Nothing on the block"
                                text="List an owned photograph and invite collectors to bid."
                                href="/auctions/create"
                                cta="Start an auction"
                            />
                        ) : (
                            <div className="mt-4 space-y-2">
                                {auctions.map((auction) => (
                                    <Link
                                        key={auction.id}
                                        href={`/auctions/${auction.id}`}
                                        className="flex items-center gap-3 rounded-2xl border border-line bg-surface p-3 transition hover:border-ink/30"
                                    >
                                        <img
                                            src={`/images/${auction.storage_path}/thumb.jpg`}
                                            alt={auction.title}
                                            className="size-12 rounded-xl object-cover"
                                        />
                                        <div className="min-w-0 flex-1">
                                            <p className="truncate text-sm font-semibold">{auction.title}</p>
                                            <p className="mt-0.5 text-[11px] text-muted">
                                                {auction.current_bid_cents == null
                                                    ? 'No bids yet'
                                                    : formatMoneyBoth(
                                                          auction.current_bid_cents,
                                                          auction.currency,
                                                          money.usd_rate,
                                                      )}
                                            </p>
                                        </div>
                                        <span className="rounded-full bg-panel px-2.5 py-1 text-[10px] font-semibold uppercase tracking-wide text-muted">
                                            {timeLeft(auction.ends_at)}
                                        </span>
                                    </Link>
                                ))}
                            </div>
                        )}
                    </section>
                </div>

                <section className="mt-8">
                    <div className="flex items-center justify-between">
                        <h2 className="font-display text-2xl tracking-tight">Latest wallet activity</h2>
                        <Link href="/studio/wallet" className="text-xs font-semibold text-accent">
                            Open wallet
                        </Link>
                    </div>
                    <div className="mt-4 divide-y divide-line rounded-2xl border border-line bg-surface">
                        {transactions.length === 0 ? (
                            <p className="px-4 py-8 text-center text-sm text-muted">No wallet activity yet.</p>
                        ) : (
                            transactions.map((transaction) => (
                                <div
                                    key={transaction.id}
                                    className="flex items-center justify-between gap-4 px-4 py-3 text-sm"
                                >
                                    <div className="min-w-0">
                                        <p className="truncate font-medium capitalize">
                                            {transaction.kind.replaceAll('_', ' ')}
                                        </p>
                                        <p className="truncate text-[11px] text-muted">
                                            {transaction.memo ?? formatDateTime(transaction.created_at)}
                                        </p>
                                    </div>
                                    <span className="shrink-0 font-semibold tabular-nums">
                                        {formatMoneyBoth(
                                            transaction.amount_cents,
                                            transaction.currency,
                                            money.usd_rate,
                                        )}
                                    </span>
                                </div>
                            ))
                        )}
                    </div>
                </section>
            </section>
        </Layout>
    );
}

function Stat({ icon: Icon, label, value, href }: { icon: typeof Camera; label: string; value: number; href: string }) {
    return (
        <Link href={href} className="rounded-2xl border border-line bg-surface p-4 transition hover:border-ink/30">
            <Icon className="size-4 text-accent" />
            <p className="mt-3 font-display text-3xl tabular-nums">{value}</p>
            <p className="text-[10px] uppercase tracking-[0.14em] text-muted">{label}</p>
        </Link>
    );
}

function Empty({
    icon: Icon,
    title,
    text,
    href,
    cta,
}: {
    icon: typeof Camera;
    title: string;
    text: string;
    href: string;
    cta: string;
}) {
    return (
        <div className="mt-4 rounded-2xl border border-dashed border-line bg-surface px-5 py-10 text-center">
            <Icon className="mx-auto size-6 text-muted/50" />
            <p className="mt-3 font-display text-xl">{title}</p>
            <p className="mx-auto mt-1 max-w-xs text-xs leading-relaxed text-muted">{text}</p>
            <Link href={href} className="mt-4 inline-flex text-xs font-semibold text-accent">
                {cta} →
            </Link>
        </div>
    );
}
