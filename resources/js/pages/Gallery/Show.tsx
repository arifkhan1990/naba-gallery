import { useState } from 'react';
import { Link, usePage } from '@inertiajs/react';
import {
    ArrowLeft,
    ArrowUpRight,
    CalendarDays,
    Check,
    Copy,
    Download,
    Eye,
    Gavel,
    Heart,
    History,
    Layers,
    Lock,
    Maximize2,
    ShoppingBag,
    Tag as TagIcon,
    UserRound,
} from 'lucide-react';

import Layout from '../../components/Layout';
import AuctionPanel from '../../components/auctions/AuctionPanel';
import CollectionPicker from '../../components/gallery/CollectionPicker';
import FavoriteButton from '../../components/gallery/FavoriteButton';
import Lightbox from '../../components/gallery/Lightbox';
import MasonryGrid from '../../components/gallery/MasonryGrid';
import SmartImage from '../../components/gallery/SmartImage';
import type { AuctionSummary, Photo, PhotoEvent, PhotoOwnership, SharedProps, UserSummary } from '../../types';
import {
    formatCount,
    formatDate,
    formatDateTime,
    orientationLabel,
    photoAsset,
    photoWebpSrcSet,
    photoDownloadUrl,
    sourceLabel,
} from '../../lib/utils';

interface Props {
    photo: Photo;
    related: Photo[];
    description: string;
    ownership: PhotoOwnership | null;
    owner: UserSummary | null;
    provenance: PhotoEvent[];
    active_auction: AuctionSummary | null;
    viewer_is_owner: boolean;
}

export default function PhotoShow({
    photo,
    related,
    description,
    ownership,
    owner,
    provenance,
    active_auction,
    viewer_is_owner,
}: Props) {
    const page = usePage();
    const props = page.props as unknown as SharedProps;
    const favorited = props.favorite_ids?.includes(photo.id) ?? false;
    const [copied, setCopied] = useState(false);
    const [lightbox, setLightbox] = useState<number | null>(null);

    async function copyLink() {
        try {
            await navigator.clipboard.writeText(window.location.href);
            setCopied(true);
            window.setTimeout(() => setCopied(false), 1800);
        } catch {
            setCopied(false);
        }
    }

    return (
        <Layout wide>
            <div className="mx-auto w-full max-w-[1600px] px-4 py-8 sm:px-6 lg:px-8">
                <div className="flex items-center gap-2 text-xs text-muted">
                    <Link href="/" className="flex items-center gap-1.5 transition hover:text-ink">
                        <ArrowLeft className="size-3.5" />
                        Archive
                    </Link>
                    <span className="text-line">/</span>
                    <span className="line-clamp-1 text-ink">{photo.title}</span>
                </div>

                <div className="mt-6 grid gap-8 lg:grid-cols-[minmax(0,1fr)_360px]">
                    <div>
                        <div
                            className="relative flex max-h-[78vh] items-center justify-center overflow-hidden rounded-3xl border border-line bg-panel"
                            style={{ backgroundColor: photo.dominant_color }}
                        >
                            <SmartImage
                                src={photoAsset(photo, 'large')}
                                srcSet={photoWebpSrcSet(photo, 'large')}
                                sizes="(min-width: 1536px) 1170px, (min-width: 1024px) calc(100vw - 420px), 100vw"
                                alt={photo.title}
                                width={photo.width}
                                height={photo.height}
                                placeholder={photo.placeholder}
                                className="max-h-[78vh] w-full bg-transparent"
                                imageClassName="max-h-[78vh] w-full object-contain"
                                priority
                            />
                            <a
                                href={photoAsset(photo, 'large')}
                                target="_blank"
                                rel="noreferrer"
                                className="absolute right-4 top-4 flex size-9 items-center justify-center rounded-full border border-white/20 bg-black/35 text-white backdrop-blur-md transition hover:bg-black/60"
                                aria-label="View full size"
                            >
                                <Maximize2 className="size-4" />
                            </a>
                        </div>

                        <div className="mt-4 flex flex-wrap items-center gap-x-3 gap-y-1 text-xs text-muted">
                            <span className="font-semibold uppercase tracking-[0.16em] text-ink">
                                {sourceLabel(photo.source)}
                            </span>
                            <span className="size-1 rounded-full bg-line" />
                            <span>{photo.author}</span>
                            {ownership && (
                                <>
                                    <span className="size-1 rounded-full bg-line" />
                                    <span className="inline-flex items-center gap-1 font-medium text-ink">
                                        <UserRound className="size-3" />
                                        Owned by {owner?.name ?? 'a member'}
                                    </span>
                                </>
                            )}
                            <span className="size-1 rounded-full bg-line" />
                            <span className="flex items-center gap-1">
                                <CalendarDays className="size-3" />
                                {formatDate(photo.created_at)}
                            </span>
                            {photo.source_url && (
                                <>
                                    <span className="size-1 rounded-full bg-line" />
                                    <a
                                        href={photo.source_url}
                                        target="_blank"
                                        rel="noreferrer"
                                        className="inline-flex items-center gap-1 transition hover:text-ink"
                                    >
                                        Original
                                        <ArrowUpRight className="size-3" />
                                    </a>
                                </>
                            )}
                        </div>
                    </div>

                    <aside className="lg:sticky lg:top-24 lg:self-start">
                        <div className="flex flex-wrap items-center gap-2">
                            <FavoriteButton photoSlug={photo.slug} favorited={favorited} label tone="surface" />
                            <CollectionPicker photoId={photo.id} label tone="surface" placement="bottom" />
                            {photo.merch_enabled && (
                                <Link
                                    href={`/merch?photo=${photo.slug}`}
                                    className="inline-flex h-9 items-center gap-2 rounded-full bg-accent px-4 text-xs font-semibold text-accent-ink transition hover:bg-ink hover:text-canvas"
                                >
                                    <ShoppingBag className="size-3.5" />
                                    Print this
                                </Link>
                            )}
                            {!ownership || viewer_is_owner ? (
                                <a
                                    href={photoDownloadUrl(photo)}
                                    className="inline-flex h-9 items-center gap-2 rounded-full bg-ink px-4 text-xs font-semibold text-canvas transition hover:bg-accent hover:text-accent-ink"
                                >
                                    <Download className="size-3.5" />
                                    Download
                                </a>
                            ) : (
                                <span className="inline-flex h-9 items-center gap-1.5 rounded-full border border-line bg-surface px-4 text-xs font-semibold text-muted">
                                    <Lock className="size-3.5" />
                                    Original is owner-only
                                </span>
                            )}
                            <button
                                type="button"
                                onClick={copyLink}
                                className="flex size-9 items-center justify-center rounded-full border border-line bg-surface text-muted transition hover:text-ink"
                                aria-label="Copy link"
                            >
                                {copied ? <Check className="size-3.5" /> : <Copy className="size-3.5" />}
                            </button>
                        </div>

                        <h1 className="mt-6 font-display text-4xl leading-[1.05] tracking-tight text-balance">
                            {photo.title}
                        </h1>
                        <p className="mt-3 text-sm leading-relaxed text-muted">{description}</p>

                        <div className="mt-6 grid grid-cols-3 gap-2">
                            <Metric icon={Eye} value={photo.views_count} label="Views" />
                            <Metric icon={Heart} value={photo.favorites_count} label="Saves" />
                            <Metric icon={Download} value={photo.downloads_count} label="Downloads" />
                        </div>

                        <div className="mt-6 divide-y divide-line rounded-2xl border border-line bg-surface px-4">
                            <InfoRow label="Dimensions" value={`${photo.width} × ${photo.height}`} />
                            <InfoRow label="Orientation" value={orientationLabel(photo.orientation)} />
                            <InfoRow
                                label="Dominant color"
                                value={
                                    <span className="flex items-center gap-2">
                                        <span
                                            className="size-3 rounded-full border border-line"
                                            style={{ backgroundColor: photo.dominant_color }}
                                        />
                                        {photo.dominant_color}
                                    </span>
                                }
                            />
                            <InfoRow
                                label="License"
                                value={
                                    photo.license_url ? (
                                        <a
                                            href={photo.license_url}
                                            target="_blank"
                                            rel="noreferrer"
                                            className="underline decoration-line underline-offset-4 hover:text-accent"
                                        >
                                            {photo.license}
                                        </a>
                                    ) : (
                                        photo.license
                                    )
                                }
                            />
                            {ownership && (
                                <InfoRow
                                    label="Current owner"
                                    value={
                                        <span className="inline-flex items-center gap-1.5">
                                            <UserRound className="size-3.5 text-muted" />
                                            {owner?.name ?? 'Member'}
                                        </span>
                                    }
                                />
                            )}
                            <InfoRow
                                label="Source"
                                value={
                                    photo.source_url ? (
                                        <a
                                            href={photo.source_url}
                                            target="_blank"
                                            rel="noreferrer"
                                            className="inline-flex items-center gap-1 underline decoration-line underline-offset-4 hover:text-accent"
                                        >
                                            {sourceLabel(photo.source)}
                                            <ArrowUpRight className="size-3" />
                                        </a>
                                    ) : (
                                        sourceLabel(photo.source)
                                    )
                                }
                            />
                        </div>

                        {(active_auction || viewer_is_owner) && (
                            <div className="mt-5 rounded-2xl border border-accent/30 bg-accent/5 p-4">
                                <div className="flex items-center gap-1.5 text-[10px] font-semibold uppercase tracking-[0.16em] text-accent">
                                    <Gavel className="size-3.5" />
                                    Ownership market
                                </div>
                                {active_auction ? (
                                    <div className="mt-2">
                                        <AuctionPanel
                                            auction={active_auction}
                                            money={props.money}
                                            viewer={props.auth?.user?.id ?? null}
                                        />
                                    </div>
                                ) : (
                                    <>
                                        <p className="mt-2 text-xs leading-relaxed text-muted">
                                            You own the rights to exhibit and resell this work. Authorship stays with{' '}
                                            {photo.author}.
                                        </p>
                                        <Link
                                            href={`/auctions/create?photo_id=${photo.id}`}
                                            className="mt-3 inline-flex h-9 items-center gap-2 rounded-full bg-ink px-4 text-xs font-semibold text-canvas transition hover:bg-accent hover:text-accent-ink"
                                        >
                                            <Gavel className="size-3.5" />
                                            Auction ownership
                                        </Link>
                                    </>
                                )}
                            </div>
                        )}

                        {photo.tags && photo.tags.length > 0 && (
                            <div className="mt-5">
                                <div className="flex items-center gap-1.5 text-[10px] font-semibold uppercase tracking-[0.18em] text-muted">
                                    <TagIcon className="size-3" />
                                    Tags
                                </div>
                                <div className="mt-2 flex flex-wrap gap-1.5">
                                    {photo.tags.map((tag) => (
                                        <Link
                                            key={tag.id}
                                            href={`/?tag=${tag.slug}`}
                                            className="rounded-full border border-line bg-surface px-2.5 py-1 text-[11px] text-muted transition hover:border-ink/30 hover:text-ink"
                                        >
                                            #{tag.name}
                                        </Link>
                                    ))}
                                </div>
                            </div>
                        )}
                    </aside>
                </div>

                {provenance.length > 0 && (
                    <section className="mt-16 border-t border-line/70 pt-10">
                        <div className="mb-6 flex items-center gap-2">
                            <History className="size-4 text-accent" />
                            <h2 className="font-display text-3xl tracking-tight">Provenance</h2>
                        </div>
                        <ol className="relative ml-3 border-l border-line">
                            {provenance.map((event) => (
                                <li key={event.id} className="mb-5 ml-6 last:mb-0">
                                    <span className="absolute -left-[7px] mt-1.5 size-3 rounded-full border-2 border-canvas bg-accent" />
                                    <p className="text-sm font-medium">{event.summary}</p>
                                    <p className="mt-0.5 text-[11px] text-muted">
                                        {event.actor_name ? `${event.actor_name} · ` : ''}
                                        {formatDateTime(event.created_at)}
                                    </p>
                                </li>
                            ))}
                        </ol>
                    </section>
                )}

                {related.length > 0 && (
                    <section className="mt-16 border-t border-line/70 pt-10">
                        <div className="mb-6 flex items-center gap-2">
                            <Layers className="size-4 text-accent" />
                            <h2 className="font-display text-3xl tracking-tight">More like this</h2>
                        </div>
                        <MasonryGrid photos={related} onOpen={setLightbox} priorityCount={0} />
                    </section>
                )}
            </div>

            {lightbox !== null && related[lightbox] && (
                <Lightbox
                    photos={related}
                    index={lightbox}
                    onClose={() => setLightbox(null)}
                    onNavigate={setLightbox}
                />
            )}
        </Layout>
    );
}

function Metric({ icon: Icon, value, label }: { icon: typeof Eye; value: number; label: string }) {
    return (
        <div className="rounded-2xl border border-line bg-surface p-3">
            <Icon className="size-3.5 text-muted" />
            <p className="mt-2 font-display text-2xl tabular-nums">{formatCount(value)}</p>
            <p className="text-[10px] uppercase tracking-[0.14em] text-muted">{label}</p>
        </div>
    );
}

function InfoRow({ label, value }: { label: string; value: React.ReactNode }) {
    return (
        <div className="flex items-center justify-between gap-4 py-3 text-sm">
            <span className="text-muted">{label}</span>
            <span className="text-right font-medium">{value}</span>
        </div>
    );
}
