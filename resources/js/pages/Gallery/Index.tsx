import { useState } from 'react';
import { Link } from '@inertiajs/react';
import {
    ArrowRight,
    Camera,
    Gavel,
    Heart,
    Images,
    Presentation,
    Radio,
    Sparkles,
    Tag as TagIcon,
    Timer,
} from 'lucide-react';

import Layout from '../../components/Layout';
import Countdown from '../../components/exhibitions/Countdown';
import FilterBar from '../../components/gallery/FilterBar';
import InfinitePhotoGrid from '../../components/gallery/InfinitePhotoGrid';
import Lightbox from '../../components/gallery/Lightbox';
import SmartImage from '../../components/gallery/SmartImage';
import type { CursorPaginator, Filters, Photo, PhotoStats, TagChip } from '../../types';
import { formatCount, formatMoney, photoAsset, photoWebpSrcSet, sourceLabel } from '../../lib/utils';

interface LiveRoom {
    id: number;
    title: string;
    slug: string;
    cover: string | null;
    host_name: string;
    items_count: number;
    starts_at: string | null;
    ends_at: string | null;
}

interface LiveAuction {
    id: number;
    photo_id: number;
    photo_slug: string;
    title: string;
    storage_path: string;
    currency: string;
    current_bid_cents: number | null;
    starting_bid_cents: number;
    bid_count: number;
    ends_at: string;
}

interface Props {
    photos: CursorPaginator<Photo>;
    filters: Filters;
    stats: PhotoStats;
    tags: TagChip[];
    featured: Photo[];
    live_rooms: LiveRoom[];
    live_auctions: LiveAuction[];
}

export default function GalleryIndex({ photos, filters, stats, tags, featured, live_rooms, live_auctions }: Props) {
    const [lightbox, setLightbox] = useState<number | null>(null);
    const activePhoto = lightbox !== null ? photos.data[lightbox] : null;

    return (
        <Layout wide>
            <section className="relative overflow-hidden border-b border-line/60">
                <div className="pointer-events-none absolute inset-0">
                    <div className="absolute -left-32 top-0 size-[32rem] rounded-full bg-accent/10 blur-3xl" />
                    <div className="absolute -right-32 bottom-0 size-[28rem] rounded-full bg-[#5a7d6e]/10 blur-3xl dark:bg-[#6f8fbf]/10" />
                </div>

                <div className="relative mx-auto grid w-full max-w-[1600px] items-center gap-12 px-4 pb-14 pt-14 sm:px-6 lg:grid-cols-[1.05fr_0.95fr] lg:px-8 lg:pb-20 lg:pt-20">
                    <div>
                        <div className="flex items-center gap-2 text-[11px] font-semibold uppercase tracking-[0.24em] text-muted">
                            <span className="flex size-5 items-center justify-center rounded-full bg-accent/10 text-accent">
                                <Sparkles className="size-3" />
                            </span>
                            The open web, curated
                        </div>

                        <h1 className="mt-5 max-w-3xl font-display text-5xl leading-[0.95] tracking-tight text-balance sm:text-6xl lg:text-7xl">
                            A living archive of <span className="italic text-accent">remarkable</span> photographs.
                        </h1>

                        <p className="mt-6 max-w-xl text-base leading-relaxed text-muted">
                            We gather striking images from open sources, store every original, and present them in a
                            calm, fast gallery built for looking closely.
                        </p>

                        <div className="mt-8 flex flex-wrap items-center gap-3">
                            <a
                                href="#archive"
                                className="group inline-flex h-11 items-center gap-2 rounded-full bg-ink px-5 text-sm font-semibold text-canvas transition hover:bg-accent hover:text-accent-ink"
                            >
                                Browse the archive
                                <ArrowRight className="size-4 transition group-hover:translate-x-0.5" />
                            </a>
                            <Link
                                href="/about"
                                className="inline-flex h-11 items-center rounded-full border border-line px-5 text-sm font-medium text-muted transition hover:border-ink/30 hover:text-ink"
                            >
                                How it works
                            </Link>
                        </div>

                        <div className="mt-10 grid max-w-lg grid-cols-3 gap-4 border-t border-line/80 pt-6">
                            <Stat icon={Camera} value={stats.photos} label="Photographs" />
                            <Stat icon={TagIcon} value={stats.tags} label="Tags" />
                            <Stat icon={Heart} value={stats.favorites} label="Saves" />
                        </div>
                    </div>

                    <HeroCollage photos={featured} />
                </div>
            </section>

            {live_rooms.length > 0 && (
                <section className="mx-auto w-full max-w-[1600px] px-4 pt-8 sm:px-6 lg:px-8">
                    <div className="flex flex-wrap items-end justify-between gap-3">
                        <div>
                            <div className="flex items-center gap-2 text-[10px] font-semibold uppercase tracking-[0.22em] text-red-500">
                                <Radio className="size-3.5" />
                                Happening now
                            </div>
                            <h2 className="mt-2 font-display text-3xl tracking-tight">Live exhibitions</h2>
                        </div>
                        <Link
                            href="/exhibitions"
                            className="inline-flex items-center gap-1 text-xs font-semibold text-accent"
                        >
                            All rooms
                            <ArrowRight className="size-3.5" />
                        </Link>
                    </div>
                    <div className="mt-4 grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
                        {live_rooms.map((room) => (
                            <Link
                                key={room.id}
                                href={`/exhibitions/${room.slug}`}
                                className="group flex items-center gap-3 overflow-hidden rounded-2xl border border-line bg-surface p-2 transition hover:border-accent/50"
                            >
                                <div className="relative size-20 shrink-0 overflow-hidden rounded-xl bg-panel">
                                    {room.cover ? (
                                        <img
                                            src={`/images/${room.cover}/thumb.jpg`}
                                            alt=""
                                            className="size-full object-cover transition duration-700 group-hover:scale-105"
                                        />
                                    ) : (
                                        <div className="flex size-full items-center justify-center">
                                            <Presentation className="size-6 text-muted/30" />
                                        </div>
                                    )}
                                    <span className="absolute left-1.5 top-1.5 flex size-2 rounded-full bg-red-500 ring-2 ring-white/60" />
                                </div>
                                <div className="min-w-0 flex-1 py-1">
                                    <p className="truncate font-display text-xl leading-tight">{room.title}</p>
                                    <p className="truncate text-[11px] text-muted">
                                        {room.host_name} · {room.items_count} work
                                        {room.items_count === 1 ? '' : 's'}
                                    </p>
                                    <p className="mt-1 inline-flex items-center gap-1 text-[10px] font-semibold text-red-500">
                                        <Radio className="size-3" />
                                        <Countdown to={room.ends_at} prefix="closes in " endedLabel="closing" />
                                    </p>
                                </div>
                            </Link>
                        ))}
                    </div>
                </section>
            )}

            {live_auctions.length > 0 && (
                <section className="mx-auto w-full max-w-[1600px] px-4 pt-8 sm:px-6 lg:px-8">
                    <div className="flex flex-wrap items-end justify-between gap-3">
                        <div>
                            <div className="flex items-center gap-2 text-[10px] font-semibold uppercase tracking-[0.22em] text-accent">
                                <Gavel className="size-3.5" />
                                Ownership market
                            </div>
                            <h2 className="mt-2 font-display text-3xl tracking-tight">Auctions closing soon</h2>
                        </div>
                        <Link
                            href="/my-bids"
                            className="inline-flex items-center gap-1 text-xs font-semibold text-accent"
                        >
                            My bids
                            <ArrowRight className="size-3.5" />
                        </Link>
                    </div>
                    <div className="mt-4 grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
                        {live_auctions.map((auction) => (
                            <Link
                                key={auction.id}
                                href={`/auctions/${auction.id}`}
                                className="group overflow-hidden rounded-2xl border border-line bg-surface transition hover:border-accent/50"
                            >
                                <div className="relative aspect-[4/3] bg-panel">
                                    <img
                                        src={`/images/${auction.storage_path}/medium.jpg`}
                                        alt={auction.title}
                                        className="size-full object-cover transition duration-700 group-hover:scale-[1.03]"
                                    />
                                    <span className="absolute left-2 top-2 inline-flex items-center gap-1 rounded-full bg-black/60 px-2 py-1 text-[10px] font-semibold text-white backdrop-blur">
                                        <Timer className="size-3" />
                                        <Countdown to={auction.ends_at} prefix="ends in " endedLabel="closing" />
                                    </span>
                                </div>
                                <div className="p-3">
                                    <p className="truncate font-display text-lg leading-tight">{auction.title}</p>
                                    <div className="mt-1.5 flex items-end justify-between gap-2">
                                        <div>
                                            <p className="text-[9px] font-semibold uppercase tracking-[0.14em] text-muted">
                                                Current bid
                                            </p>
                                            <p className="font-display text-xl tabular-nums">
                                                {formatMoney(
                                                    auction.current_bid_cents ?? auction.starting_bid_cents,
                                                    auction.currency,
                                                )}
                                            </p>
                                        </div>
                                        <span className="text-[10px] text-muted">
                                            {auction.bid_count} bid{auction.bid_count === 1 ? '' : 's'}
                                        </span>
                                    </div>
                                </div>
                            </Link>
                        ))}
                    </div>
                </section>
            )}

            <FilterBar filters={filters} tags={tags} />

            <section id="archive" className="mx-auto w-full max-w-[1600px] px-4 py-10 sm:px-6 lg:px-8">
                <div className="mb-6 flex items-end justify-between gap-4">
                    <div>
                        <div className="flex items-center gap-2 text-[10px] font-semibold uppercase tracking-[0.22em] text-muted">
                            <span className="size-1.5 animate-pulse rounded-full bg-accent" />
                            Now showing
                        </div>
                        <h2 className="mt-2 font-display text-3xl tracking-tight sm:text-4xl">
                            {filters.tag ? `#${filters.tag}` : filteredTitle(filters)}
                        </h2>
                    </div>
                    <p className="hidden text-xs text-muted sm:block">
                        {formatCount(photos.data.length)} photograph
                        {photos.data.length === 1 ? '' : 's'} loaded
                    </p>
                </div>

                {photos.data.length === 0 ? (
                    <EmptyArchive filters={filters} />
                ) : (
                    <InfinitePhotoGrid photos={photos} onOpen={setLightbox} />
                )}
            </section>

            {activePhoto && (
                <Lightbox
                    photos={photos.data}
                    index={lightbox ?? 0}
                    onClose={() => setLightbox(null)}
                    onNavigate={setLightbox}
                />
            )}
        </Layout>
    );
}

function Stat({ icon: Icon, value, label }: { icon: typeof Camera; value: number; label: string }) {
    return (
        <div>
            <div className="flex items-center gap-1.5 text-muted">
                <Icon className="size-3.5" />
                <span className="text-[10px] font-semibold uppercase tracking-[0.16em]">{label}</span>
            </div>
            <p className="mt-1 font-display text-3xl tracking-tight">{formatCount(value)}</p>
        </div>
    );
}

function HeroCollage({ photos }: { photos: Photo[] }) {
    const images = photos.slice(0, 3);

    if (images.length === 0) {
        return (
            <div className="relative hidden aspect-[4/5] max-h-[620px] overflow-hidden rounded-[2rem] border border-line bg-panel lg:block">
                <div className="absolute inset-0 bg-[radial-gradient(circle_at_30%_20%,var(--accent),transparent_55%)] opacity-25" />
                <div className="absolute inset-0 flex items-center justify-center">
                    <Images className="size-16 text-muted/30" />
                </div>
            </div>
        );
    }

    return (
        <div className="relative hidden h-[560px] lg:block">
            <div className="absolute inset-0 -rotate-2 rounded-[2rem] border border-line bg-panel" />
            <a
                href={`/photos/${images[0].slug}`}
                className="group absolute left-4 top-6 z-10 block h-[380px] w-[62%] overflow-hidden rounded-[1.5rem] border border-white/10 shadow-2xl"
            >
                <SmartImage
                    src={photoAsset(images[0], 'medium')}
                    srcSet={photoWebpSrcSet(images[0], 'medium')}
                    sizes="(min-width: 1024px) 500px, 100vw"
                    alt={images[0].title}
                    width={images[0].width}
                    height={images[0].height}
                    placeholder={images[0].placeholder}
                    className="h-full w-full transition duration-700 group-hover:scale-[1.03]"
                    fade={false}
                />
                <span className="absolute inset-x-0 bottom-0 bg-gradient-to-t from-black/70 to-transparent p-5 pt-16 text-white">
                    <span className="font-display text-xl">{images[0].title}</span>
                    <span className="mt-1 block text-[11px] text-white/65">{images[0].author}</span>
                </span>
            </a>

            {images.slice(1, 3).map((photo, index) => (
                <a
                    key={photo.id}
                    href={`/photos/${photo.slug}`}
                    className="group absolute right-0 overflow-hidden rounded-[1.25rem] border border-white/10 shadow-2xl"
                    style={{
                        top: index === 0 ? '80px' : '300px',
                        width: '46%',
                        height: index === 0 ? '240px' : '170px',
                    }}
                >
                    <SmartImage
                        src={photoAsset(photo, 'medium')}
                        srcSet={photoWebpSrcSet(photo, 'medium')}
                        sizes="(min-width: 1024px) 340px, 100vw"
                        alt={photo.title}
                        width={photo.width}
                        height={photo.height}
                        placeholder={photo.placeholder}
                        className="h-full w-full transition duration-700 group-hover:scale-[1.04]"
                    />
                </a>
            ))}

            <div className="absolute bottom-6 left-8 right-8 z-20 flex items-center justify-between rounded-2xl border border-line bg-surface/85 px-4 py-3 backdrop-blur-xl">
                <div className="flex items-center gap-2 text-xs text-muted">
                    <Sparkles className="size-3.5 text-accent" />
                    Curated daily from open collections
                </div>
                <Link href="/about" className="text-xs font-semibold text-accent">
                    How Naba curates
                </Link>
            </div>
        </div>
    );
}

function EmptyArchive({ filters }: { filters: Filters }) {
    const filtered = Object.values(filters).some(Boolean);

    return (
        <div className="rounded-3xl border border-dashed border-line bg-surface px-6 py-20 text-center">
            <div className="mx-auto flex size-14 items-center justify-center rounded-2xl bg-panel text-muted">
                <Camera className="size-6" />
            </div>
            <h3 className="mt-5 font-display text-2xl">
                {filtered ? 'No photographs match these filters' : 'The archive is waiting'}
            </h3>
            <p className="mx-auto mt-2 max-w-md text-sm leading-relaxed text-muted">
                {filtered
                    ? 'Try clearing a filter or searching for something broader.'
                    : 'An admin can import the first collection from the gallery admin panel.'}
            </p>
            {filtered ? (
                <Link
                    href="/"
                    className="mt-6 inline-flex h-10 items-center rounded-full bg-ink px-5 text-sm font-semibold text-canvas"
                >
                    Clear filters
                </Link>
            ) : (
                <Link
                    href="/admin/imports"
                    className="mt-6 inline-flex h-10 items-center rounded-full bg-ink px-5 text-sm font-semibold text-canvas"
                >
                    Import photographs
                </Link>
            )}
        </div>
    );
}

function filteredTitle(filters: Filters): string {
    if (filters.source) {
        return `${sourceLabel(filters.source)} photographs`;
    }

    if (filters.color) {
        return `${filters.color.charAt(0).toUpperCase()}${filters.color.slice(1)} photographs`;
    }

    if (filters.orientation) {
        return `${filters.orientation.charAt(0).toUpperCase()}${filters.orientation.slice(1)} photographs`;
    }

    if (filters.search) {
        return 'Search results';
    }

    return 'The archive';
}
