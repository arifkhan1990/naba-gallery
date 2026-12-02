import { useState } from 'react';
import { Link } from '@inertiajs/react';
import { ArrowRight, Heart } from 'lucide-react';

import Layout from '../../components/Layout';
import Lightbox from '../../components/gallery/Lightbox';
import MasonryGrid from '../../components/gallery/MasonryGrid';
import type { Photo } from '../../types';

interface Props {
    photos: Photo[];
    count: number;
}

export default function FavoritesIndex({ photos, count }: Props) {
    const [lightbox, setLightbox] = useState<number | null>(null);

    return (
        <Layout wide>
            <section className="mx-auto w-full max-w-[1600px] px-4 pb-8 pt-12 sm:px-6 lg:px-8 lg:pt-16">
                <div className="flex items-center gap-2 text-[10px] font-semibold uppercase tracking-[0.22em] text-muted">
                    <Heart className="size-3.5 text-accent" />
                    Your library
                </div>
                <div className="mt-3 flex flex-col justify-between gap-4 sm:flex-row sm:items-end">
                    <div>
                        <h1 className="font-display text-5xl tracking-tight sm:text-6xl">Favorites</h1>
                        <p className="mt-3 max-w-xl text-sm leading-relaxed text-muted">
                            {count > 0
                                ? `${count} photograph${count === 1 ? '' : 's'} you have saved. Your favorites live in this browser session.`
                                : 'Save photographs as you browse and they will wait for you here.'}
                        </p>
                    </div>
                    <Link
                        href="/"
                        className="inline-flex h-10 w-fit items-center gap-2 rounded-full border border-line bg-surface px-4 text-sm font-medium text-muted transition hover:border-ink/30 hover:text-ink"
                    >
                        Keep exploring
                        <ArrowRight className="size-3.5" />
                    </Link>
                </div>
            </section>

            <section className="mx-auto w-full max-w-[1600px] px-4 pb-10 sm:px-6 lg:px-8">
                {photos.length === 0 ? (
                    <div className="rounded-3xl border border-dashed border-line bg-surface px-6 py-24 text-center">
                        <div className="mx-auto flex size-14 items-center justify-center rounded-2xl bg-panel text-muted">
                            <Heart className="size-6" />
                        </div>
                        <h2 className="mt-5 font-display text-2xl">Nothing saved yet</h2>
                        <p className="mx-auto mt-2 max-w-md text-sm leading-relaxed text-muted">
                            Tap the heart on any photograph to keep it close. Open the lightbox for a closer look before
                            you decide.
                        </p>
                        <Link
                            href="/"
                            className="mt-6 inline-flex h-10 items-center rounded-full bg-ink px-5 text-sm font-semibold text-canvas"
                        >
                            Browse the archive
                        </Link>
                    </div>
                ) : (
                    <MasonryGrid photos={photos} onOpen={setLightbox} />
                )}
            </section>

            {lightbox !== null && photos[lightbox] && (
                <Lightbox photos={photos} index={lightbox} onClose={() => setLightbox(null)} onNavigate={setLightbox} />
            )}
        </Layout>
    );
}
