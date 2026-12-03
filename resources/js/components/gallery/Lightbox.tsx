import { useEffect, useRef, useState } from 'react';
import { usePage } from '@inertiajs/react';
import {
    ArrowUpRight,
    Check,
    ChevronLeft,
    ChevronRight,
    Copy,
    Download,
    Eye,
    Heart,
    ImageIcon,
    Loader2,
    X,
} from 'lucide-react';

import type { Photo, SharedProps } from '../../types';
import {
    cn,
    formatCount,
    orientationLabel,
    photoAsset,
    photoDownloadUrl,
    photoWebp,
    photoWebpSrcSet,
    sourceLabel,
} from '../../lib/utils';
import CollectionPicker from './CollectionPicker';
import FavoriteButton from './FavoriteButton';

interface Props {
    photos: Photo[];
    index: number;
    onClose: () => void;
    onNavigate: (index: number) => void;
    onRemove?: (photo: Photo) => void;
}

export default function Lightbox({ photos, index, onClose, onNavigate, onRemove }: Props) {
    const page = usePage();
    const props = page.props as unknown as SharedProps;
    const photo = photos[index];
    const [copied, setCopied] = useState(false);
    const [loaded, setLoaded] = useState(false);
    const [webpFailed, setWebpFailed] = useState(false);
    const closeButton = useRef<HTMLButtonElement>(null);
    const favorited = props.favorite_ids?.includes(photo.id) ?? false;

    useEffect(() => {
        setLoaded(false);
        setCopied(false);
        setWebpFailed(false);
    }, [photo.id]);

    useEffect(() => {
        closeButton.current?.focus();

        const previousOverflow = document.body.style.overflow;
        document.body.style.overflow = 'hidden';

        function onKeyDown(event: KeyboardEvent) {
            if (event.key === 'Escape') {
                onClose();
            } else if (event.key === 'ArrowLeft' && index > 0) {
                onNavigate(index - 1);
            } else if (event.key === 'ArrowRight' && index < photos.length - 1) {
                onNavigate(index + 1);
            }
        }

        window.addEventListener('keydown', onKeyDown);

        return () => {
            document.body.style.overflow = previousOverflow;
            window.removeEventListener('keydown', onKeyDown);
        };
    }, [index, photos.length, onClose, onNavigate]);

    useEffect(() => {
        const neighbor = photos[index + 1];

        if (!neighbor) return;

        const dpr = window.devicePixelRatio || 1;
        const viewport = window.innerWidth >= 1024 ? window.innerWidth - 320 : window.innerWidth;
        const width = viewport * dpr >= 2000 ? 2400 : 1600;
        const image = new Image();
        image.src = photoWebp(neighbor, 'large', width);
    }, [index, photos]);

    async function copyLink() {
        try {
            await navigator.clipboard.writeText(`${window.location.origin}/photos/${photo.slug}`);
            setCopied(true);
            window.setTimeout(() => setCopied(false), 1800);
        } catch {
            setCopied(false);
        }
    }

    return (
        <div
            className="fixed inset-0 z-[80] flex flex-col bg-black/95 text-white backdrop-blur-sm"
            role="dialog"
            aria-modal="true"
            aria-label={photo.title}
            onClick={onClose}
        >
            <header
                className="flex h-14 shrink-0 items-center gap-3 border-b border-white/10 px-4 sm:px-6"
                onClick={(event) => event.stopPropagation()}
            >
                <span className="text-xs font-medium tabular-nums text-white/50">
                    {index + 1} / {photos.length}
                </span>
                <span className="hidden h-4 w-px bg-white/15 sm:block" />
                <span className="hidden truncate text-xs text-white/60 sm:block">{photo.author}</span>

                <div className="ml-auto flex items-center gap-2">
                    <FavoriteButton photoSlug={photo.slug} favorited={favorited} />
                    <CollectionPicker photoId={photo.id} placement="bottom" />
                    <a
                        href={photoDownloadUrl(photo)}
                        className="flex h-9 items-center gap-2 rounded-full border border-white/20 bg-white/10 px-3.5 text-xs font-semibold text-white transition hover:bg-white/20"
                    >
                        <Download className="size-4" />
                        <span className="hidden sm:inline">Download</span>
                    </a>
                    <button
                        ref={closeButton}
                        type="button"
                        onClick={onClose}
                        aria-label="Close lightbox"
                        className="flex size-9 items-center justify-center rounded-full border border-white/20 bg-white/10 text-white transition hover:bg-white/20"
                    >
                        <X className="size-4" />
                    </button>
                </div>
            </header>

            <div className="flex min-h-0 flex-1 flex-col lg:flex-row" onClick={(event) => event.stopPropagation()}>
                <div className="relative flex min-h-[45vh] flex-1 items-center justify-center overflow-hidden p-4 lg:min-h-0 lg:p-10">
                    <div
                        className="absolute inset-0 opacity-20 blur-3xl"
                        style={{ backgroundColor: photo.dominant_color }}
                    />

                    {!loaded && (
                        <div className="absolute inset-0 flex items-center justify-center">
                            <Loader2 className="size-6 animate-spin text-white/60" />
                        </div>
                    )}

                    <picture className="contents">
                        {!webpFailed && (
                            <source
                                type="image/webp"
                                srcSet={photoWebpSrcSet(photo, 'large')}
                                sizes="(min-width: 1024px) calc(100vw - 320px), 100vw"
                            />
                        )}
                        <img
                            src={photoAsset(photo, 'large')}
                            alt={photo.title}
                            width={photo.width}
                            height={photo.height}
                            loading="eager"
                            fetchPriority="high"
                            decoding="async"
                            onLoad={() => setLoaded(true)}
                            onError={() => {
                                if (!webpFailed) {
                                    setWebpFailed(true);
                                }
                            }}
                            className={cn(
                                'relative max-h-full max-w-full select-none rounded-lg object-contain shadow-2xl transition duration-500',
                                loaded ? 'opacity-100' : 'opacity-0',
                            )}
                        />
                    </picture>

                    {index > 0 && (
                        <button
                            type="button"
                            onClick={() => onNavigate(index - 1)}
                            aria-label="Previous photo"
                            className="absolute left-3 top-1/2 flex size-10 -translate-y-1/2 items-center justify-center rounded-full border border-white/15 bg-black/40 text-white backdrop-blur-md transition hover:bg-black/70"
                        >
                            <ChevronLeft className="size-5" />
                        </button>
                    )}
                    {index < photos.length - 1 && (
                        <button
                            type="button"
                            onClick={() => onNavigate(index + 1)}
                            aria-label="Next photo"
                            className="absolute right-3 top-1/2 flex size-10 -translate-y-1/2 items-center justify-center rounded-full border border-white/15 bg-black/40 text-white backdrop-blur-md transition hover:bg-black/70"
                        >
                            <ChevronRight className="size-5" />
                        </button>
                    )}
                </div>

                <aside className="no-scrollbar w-full shrink-0 overflow-y-auto border-t border-white/10 bg-[#0c0c0d] p-6 lg:w-80 lg:border-l lg:border-t-0">
                    <h2 className="font-display text-2xl leading-tight text-white">{photo.title}</h2>
                    <p className="mt-1 text-sm text-white/55">
                        by{' '}
                        {photo.author_url ? (
                            <a
                                href={photo.author_url}
                                target="_blank"
                                rel="noreferrer"
                                className="underline decoration-white/20 underline-offset-4 hover:text-white"
                            >
                                {photo.author}
                            </a>
                        ) : (
                            photo.author
                        )}
                    </p>

                    {photo.description && (
                        <p className="mt-4 text-sm leading-relaxed text-white/60">{photo.description}</p>
                    )}

                    <div className="mt-5 grid grid-cols-2 gap-3 text-xs">
                        <div className="rounded-xl border border-white/10 bg-white/5 p-3">
                            <span className="text-white/40">Source</span>
                            <p className="mt-1 font-medium text-white">{sourceLabel(photo.source)}</p>
                        </div>
                        <div className="rounded-xl border border-white/10 bg-white/5 p-3">
                            <span className="text-white/40">License</span>
                            {photo.license_url ? (
                                <a
                                    href={photo.license_url}
                                    target="_blank"
                                    rel="noreferrer"
                                    className="mt-1 block font-medium text-white underline decoration-white/20 underline-offset-2"
                                >
                                    {photo.license}
                                </a>
                            ) : (
                                <p className="mt-1 font-medium text-white">{photo.license}</p>
                            )}
                        </div>
                        <div className="rounded-xl border border-white/10 bg-white/5 p-3">
                            <span className="text-white/40">Dimensions</span>
                            <p className="mt-1 font-medium tabular-nums text-white">
                                {photo.width} × {photo.height}
                            </p>
                        </div>
                        <div className="rounded-xl border border-white/10 bg-white/5 p-3">
                            <span className="text-white/40">Orientation</span>
                            <p className="mt-1 font-medium text-white">{orientationLabel(photo.orientation)}</p>
                        </div>
                    </div>

                    <div className="mt-4 flex items-center gap-4 text-xs text-white/45">
                        <span className="flex items-center gap-1.5">
                            <Eye className="size-3.5" /> {formatCount(photo.views_count)}
                        </span>
                        <span className="flex items-center gap-1.5">
                            <Heart className="size-3.5" /> {formatCount(photo.favorites_count)}
                        </span>
                        <span className="flex items-center gap-1.5">
                            <ImageIcon className="size-3.5" /> {photo.color}
                        </span>
                    </div>

                    {photo.tags && photo.tags.length > 0 && (
                        <div className="mt-5">
                            <p className="text-[10px] font-semibold uppercase tracking-[0.18em] text-white/40">Tags</p>
                            <div className="mt-2 flex flex-wrap gap-1.5">
                                {photo.tags.map((tag) => (
                                    <a
                                        key={tag.id}
                                        href={`/?tag=${tag.slug}`}
                                        className="rounded-full border border-white/15 px-2.5 py-1 text-[11px] text-white/70 transition hover:border-white/40 hover:text-white"
                                    >
                                        {tag.name}
                                    </a>
                                ))}
                            </div>
                        </div>
                    )}

                    <div className="mt-6 flex flex-col gap-2">
                        <a
                            href={`/photos/${photo.slug}`}
                            className="flex h-10 items-center justify-center gap-2 rounded-xl bg-white px-4 text-sm font-semibold text-black transition hover:bg-white/90"
                        >
                            Open photo page
                            <ArrowUpRight className="size-4" />
                        </a>
                        <button
                            type="button"
                            onClick={copyLink}
                            className="flex h-10 items-center justify-center gap-2 rounded-xl border border-white/15 px-4 text-sm font-medium text-white/80 transition hover:border-white/35 hover:text-white"
                        >
                            {copied ? <Check className="size-4" /> : <Copy className="size-4" />}
                            {copied ? 'Link copied' : 'Copy link'}
                        </button>
                        {onRemove && (
                            <button
                                type="button"
                                onClick={() => onRemove(photo)}
                                className="flex h-10 items-center justify-center gap-2 rounded-xl border border-red-400/25 px-4 text-sm font-medium text-red-300 transition hover:border-red-400/50 hover:text-red-200"
                            >
                                Remove from collection
                            </button>
                        )}
                    </div>

                    {photo.source_url && (
                        <a
                            href={photo.source_url}
                            target="_blank"
                            rel="noreferrer"
                            className="mt-6 inline-flex items-center gap-1.5 text-[11px] text-white/40 transition hover:text-white/70"
                        >
                            View original source
                            <ArrowUpRight className="size-3" />
                        </a>
                    )}
                </aside>
            </div>
        </div>
    );
}
