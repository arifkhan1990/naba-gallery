import { usePage } from '@inertiajs/react';
import { ArrowUpRight, X } from 'lucide-react';

import type { Photo, SharedProps } from '../../types';
import { formatCount, photoAsset, photoWebpSrcSet, sourceLabel } from '../../lib/utils';
import FavoriteButton from './FavoriteButton';
import SmartImage from './SmartImage';

interface Props {
    photo: Photo;
    onOpen: () => void;
    onRemove?: () => void;
    priority?: boolean;
}

export default function PhotoCard({ photo, onOpen, onRemove, priority = false }: Props) {
    const page = usePage();
    const props = page.props as unknown as SharedProps;
    const favorited = props.favorite_ids?.includes(photo.id) ?? false;

    return (
        <article className="group relative mb-4 break-inside-avoid overflow-hidden rounded-2xl bg-panel">
            <button type="button" onClick={onOpen} className="block w-full cursor-zoom-in text-left">
                <div style={{ aspectRatio: `${photo.width} / ${photo.height}` }}>
                    <SmartImage
                        src={photoAsset(photo, 'thumb')}
                        srcSet={photoWebpSrcSet(photo, 'thumb')}
                        sizes="(min-width: 1536px) 380px, (min-width: 1024px) 340px, (min-width: 640px) 48vw, 92vw"
                        alt={photo.title}
                        width={photo.width}
                        height={photo.height}
                        placeholder={photo.placeholder}
                        className="h-full w-full"
                        priority={priority}
                    />
                </div>

                <span className="pointer-events-none absolute inset-0 bg-gradient-to-t from-black/75 via-black/5 to-transparent opacity-70 transition duration-500 group-hover:opacity-100 md:opacity-0" />
            </button>

            <div className="absolute left-3 top-3 flex items-center gap-1.5">
                <span className="rounded-full border border-white/15 bg-black/35 px-2.5 py-1 text-[10px] font-semibold uppercase tracking-wider text-white/85 backdrop-blur-md">
                    {sourceLabel(photo.source)}
                </span>
                {photo.featured && (
                    <span className="rounded-full bg-accent px-2.5 py-1 text-[10px] font-semibold uppercase tracking-wider text-accent-ink">
                        Pick
                    </span>
                )}
            </div>

            <FavoriteButton photoSlug={photo.slug} favorited={favorited} size="sm" className="absolute right-3 top-3" />

            {onRemove && (
                <button
                    type="button"
                    onClick={onRemove}
                    aria-label="Remove from collection"
                    className="absolute bottom-3 right-3 z-10 flex size-8 items-center justify-center rounded-full border border-white/20 bg-black/35 text-white backdrop-blur-md transition hover:bg-black/60"
                >
                    <X className="size-3.5" />
                </button>
            )}

            <div className="pointer-events-none absolute inset-x-0 bottom-0 p-4 pt-12 transition duration-300 md:translate-y-2 md:opacity-0 md:group-hover:translate-y-0 md:group-hover:opacity-100">
                <p className="line-clamp-1 font-display text-lg leading-tight text-white text-shadow">{photo.title}</p>
                <div className="mt-1 flex items-center gap-2 text-[11px] text-white/70">
                    <span className="line-clamp-1">{photo.author}</span>
                    <span className="size-1 rounded-full bg-white/40" />
                    <span>{formatCount(photo.favorites_count)} saves</span>
                </div>
            </div>

            <a
                href={`/photos/${photo.slug}`}
                className="absolute bottom-3 left-3 z-10 flex size-8 items-center justify-center rounded-full border border-white/20 bg-black/35 text-white backdrop-blur-md transition hover:bg-black/60"
                aria-label={`Open ${photo.title}`}
            >
                <ArrowUpRight className="size-3.5" />
            </a>
        </article>
    );
}
