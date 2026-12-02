import { useState } from 'react';
import { Link, router } from '@inertiajs/react';
import { ArrowLeft, ArrowRight, Check, Copy, Globe2, Lock, Trash2 } from 'lucide-react';

import Layout from '../../components/Layout';
import Lightbox from '../../components/gallery/Lightbox';
import MasonryGrid from '../../components/gallery/MasonryGrid';
import type { Collection, Photo } from '../../types';

interface Props {
    collection: Collection;
    photos: Photo[];
    is_owner: boolean;
}

export default function CollectionShow({ collection, photos, is_owner }: Props) {
    const [lightbox, setLightbox] = useState<number | null>(null);
    const [copied, setCopied] = useState(false);

    async function copyLink() {
        try {
            await navigator.clipboard.writeText(window.location.href);
            setCopied(true);
            window.setTimeout(() => setCopied(false), 1800);
        } catch {
            setCopied(false);
        }
    }

    function removePhoto(photo: Photo) {
        router.delete(`/collections/${collection.slug}/photos/${photo.slug}`, {
            preserveScroll: true,
            only: ['photos', 'collection'],
            onSuccess: () => setLightbox(null),
        });
    }

    function destroy() {
        if (!window.confirm('Delete this collection? The photographs stay in the archive.')) {
            return;
        }

        router.delete(`/collections/${collection.slug}`);
    }

    return (
        <Layout wide>
            <section className="mx-auto w-full max-w-[1600px] px-4 pb-8 pt-8 sm:px-6 lg:px-8">
                <Link
                    href="/collections"
                    className="inline-flex items-center gap-1.5 text-xs text-muted transition hover:text-ink"
                >
                    <ArrowLeft className="size-3.5" />
                    All collections
                </Link>

                <div className="mt-6 flex flex-col justify-between gap-6 sm:flex-row sm:items-end">
                    <div className="max-w-2xl">
                        <div className="flex items-center gap-2 text-[10px] font-semibold uppercase tracking-[0.22em] text-muted">
                            {collection.is_public ? <Globe2 className="size-3.5" /> : <Lock className="size-3.5" />}
                            {collection.is_public ? 'Public collection' : 'Private collection'}
                        </div>
                        <h1 className="mt-3 font-display text-5xl leading-[0.95] tracking-tight sm:text-6xl">
                            {collection.name}
                        </h1>
                        {collection.description && (
                            <p className="mt-4 max-w-xl text-sm leading-relaxed text-muted">{collection.description}</p>
                        )}
                        <p className="mt-3 text-xs text-muted">
                            {photos.length} photograph{photos.length === 1 ? '' : 's'}
                            {collection.is_public ? ' · Anyone with the link can view' : ' · Only you can view'}
                        </p>
                    </div>

                    <div className="flex flex-wrap items-center gap-2">
                        <button
                            type="button"
                            onClick={copyLink}
                            className="inline-flex h-9 items-center gap-2 rounded-full border border-line bg-surface px-4 text-xs font-semibold text-muted transition hover:border-ink/30 hover:text-ink"
                        >
                            {copied ? <Check className="size-3.5" /> : <Copy className="size-3.5" />}
                            {copied ? 'Copied' : 'Share link'}
                        </button>
                        {is_owner && (
                            <button
                                type="button"
                                onClick={destroy}
                                className="inline-flex h-9 items-center gap-2 rounded-full border border-line bg-surface px-4 text-xs font-semibold text-muted transition hover:border-red-300 hover:text-red-500"
                            >
                                <Trash2 className="size-3.5" />
                                Delete
                            </button>
                        )}
                        <Link
                            href="/"
                            className="inline-flex h-9 items-center gap-2 rounded-full bg-ink px-4 text-xs font-semibold text-canvas transition hover:bg-accent hover:text-accent-ink"
                        >
                            Add photographs
                            <ArrowRight className="size-3.5" />
                        </Link>
                    </div>
                </div>
            </section>

            <section className="mx-auto w-full max-w-[1600px] px-4 pb-10 sm:px-6 lg:px-8">
                {photos.length === 0 ? (
                    <div className="rounded-3xl border border-dashed border-line bg-surface px-6 py-24 text-center">
                        <h2 className="font-display text-2xl">This collection is empty</h2>
                        <p className="mx-auto mt-2 max-w-md text-sm leading-relaxed text-muted">
                            Open any photograph and choose “Collect” to add it here.
                        </p>
                        <Link
                            href="/"
                            className="mt-6 inline-flex h-10 items-center rounded-full bg-ink px-5 text-sm font-semibold text-canvas"
                        >
                            Browse the archive
                        </Link>
                    </div>
                ) : (
                    <MasonryGrid photos={photos} onOpen={setLightbox} onRemove={is_owner ? removePhoto : undefined} />
                )}
            </section>

            {lightbox !== null && photos[lightbox] && (
                <Lightbox
                    photos={photos}
                    index={lightbox}
                    onClose={() => setLightbox(null)}
                    onNavigate={setLightbox}
                    onRemove={is_owner ? removePhoto : undefined}
                />
            )}
        </Layout>
    );
}
