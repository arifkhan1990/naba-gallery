import { useState } from 'react';
import { Link, router, useForm } from '@inertiajs/react';
import { ArrowRight, FolderHeart, Globe2, Loader2, Lock, Plus, Trash2 } from 'lucide-react';

import Layout from '../../components/Layout';
import type { CollectionCard } from '../../types';

interface Props {
    collections: CollectionCard[];
}

export default function CollectionsIndex({ collections }: Props) {
    const [creating, setCreating] = useState(false);
    const form = useForm({ name: '', description: '' });

    function submit(event: React.FormEvent) {
        event.preventDefault();

        form.post('/collections', {
            preserveScroll: true,
            preserveState: true,
            only: ['collections'],
            onSuccess: () => {
                form.reset();
                setCreating(false);
            },
        });
    }

    function remove(slug: string) {
        if (!window.confirm('Delete this collection? The photographs stay in the archive.')) {
            return;
        }

        router.delete(`/collections/${slug}`, {
            preserveScroll: true,
            only: ['collections'],
        });
    }

    return (
        <Layout wide>
            <section className="mx-auto w-full max-w-[1600px] px-4 pb-8 pt-12 sm:px-6 lg:px-8 lg:pt-16">
                <div className="flex flex-col justify-between gap-6 sm:flex-row sm:items-end">
                    <div>
                        <div className="flex items-center gap-2 text-[10px] font-semibold uppercase tracking-[0.22em] text-muted">
                            <FolderHeart className="size-3.5 text-accent" />
                            Your library
                        </div>
                        <h1 className="mt-3 font-display text-5xl tracking-tight sm:text-6xl">Collections</h1>
                        <p className="mt-3 max-w-xl text-sm leading-relaxed text-muted">
                            Group photographs into stories, moods, or projects. Collections are private to this browser
                            until you share their link.
                        </p>
                    </div>

                    <button
                        type="button"
                        onClick={() => setCreating((current) => !current)}
                        className="inline-flex h-10 w-fit items-center gap-2 rounded-full bg-ink px-4 text-sm font-semibold text-canvas transition hover:bg-accent hover:text-accent-ink"
                    >
                        <Plus className="size-4" />
                        New collection
                    </button>
                </div>

                {creating && (
                    <form
                        onSubmit={submit}
                        className="animate-fade-up mt-6 rounded-2xl border border-line bg-surface p-4 sm:p-5"
                    >
                        <div className="grid gap-3 sm:grid-cols-[1fr_1.4fr_auto]">
                            <div>
                                <input
                                    value={form.data.name}
                                    onChange={(event) => form.setData('name', event.target.value)}
                                    placeholder="Collection name"
                                    maxLength={80}
                                    className="h-10 w-full rounded-xl border border-line bg-canvas px-3.5 text-sm outline-none transition focus:border-accent"
                                />
                                {form.errors.name && <p className="mt-1 text-xs text-red-500">{form.errors.name}</p>}
                            </div>
                            <input
                                value={form.data.description}
                                onChange={(event) => form.setData('description', event.target.value)}
                                placeholder="Optional description"
                                maxLength={280}
                                className="h-10 w-full rounded-xl border border-line bg-canvas px-3.5 text-sm outline-none transition focus:border-accent"
                            />
                            <button
                                type="submit"
                                disabled={form.processing}
                                className="inline-flex h-10 items-center justify-center gap-2 rounded-xl bg-accent px-5 text-sm font-semibold text-accent-ink transition disabled:opacity-50"
                            >
                                {form.processing && <Loader2 className="size-4 animate-spin" />}
                                Create
                            </button>
                        </div>
                    </form>
                )}
            </section>

            <section className="mx-auto w-full max-w-[1600px] px-4 pb-10 sm:px-6 lg:px-8">
                {collections.length === 0 ? (
                    <div className="rounded-3xl border border-dashed border-line bg-surface px-6 py-24 text-center">
                        <div className="mx-auto flex size-14 items-center justify-center rounded-2xl bg-panel text-muted">
                            <FolderHeart className="size-6" />
                        </div>
                        <h2 className="mt-5 font-display text-2xl">Start a collection</h2>
                        <p className="mx-auto mt-2 max-w-md text-sm leading-relaxed text-muted">
                            Gather the photographs that belong together. You can add any photo to a collection from its
                            lightbox.
                        </p>
                    </div>
                ) : (
                    <div className="grid gap-5 sm:grid-cols-2 xl:grid-cols-3">
                        {collections.map((collection) => (
                            <article
                                key={collection.id}
                                className="group overflow-hidden rounded-2xl border border-line bg-surface"
                            >
                                <Link href={`/collections/${collection.slug}`} className="block">
                                    <CollectionCover covers={collection.covers} name={collection.name} />
                                </Link>

                                <div className="p-4">
                                    <div className="flex items-start justify-between gap-3">
                                        <div className="min-w-0">
                                            <Link
                                                href={`/collections/${collection.slug}`}
                                                className="line-clamp-1 font-display text-xl tracking-tight transition hover:text-accent"
                                            >
                                                {collection.name}
                                            </Link>
                                            <p className="mt-1 text-xs text-muted">
                                                {collection.photos_count} photograph
                                                {collection.photos_count === 1 ? '' : 's'}
                                            </p>
                                        </div>
                                        <div className="flex shrink-0 items-center gap-1">
                                            <span
                                                className="flex size-7 items-center justify-center rounded-full border border-line text-muted"
                                                title={collection.is_public ? 'Public' : 'Private'}
                                            >
                                                {collection.is_public ? (
                                                    <Globe2 className="size-3.5" />
                                                ) : (
                                                    <Lock className="size-3.5" />
                                                )}
                                            </span>
                                            <button
                                                type="button"
                                                onClick={() => remove(collection.slug)}
                                                aria-label="Delete collection"
                                                className="flex size-7 items-center justify-center rounded-full border border-line text-muted transition hover:border-red-300 hover:text-red-500"
                                            >
                                                <Trash2 className="size-3.5" />
                                            </button>
                                        </div>
                                    </div>

                                    {collection.description && (
                                        <p className="mt-3 line-clamp-2 text-xs leading-relaxed text-muted">
                                            {collection.description}
                                        </p>
                                    )}

                                    <Link
                                        href={`/collections/${collection.slug}`}
                                        className="mt-4 inline-flex items-center gap-1 text-xs font-semibold text-accent"
                                    >
                                        Open collection
                                        <ArrowRight className="size-3.5" />
                                    </Link>
                                </div>
                            </article>
                        ))}
                    </div>
                )}
            </section>
        </Layout>
    );
}

function CollectionCover({ covers, name }: { covers: string[]; name: string }) {
    if (covers.length === 0) {
        return (
            <div className="flex aspect-[4/3] items-center justify-center bg-panel">
                <FolderHeart className="size-10 text-muted/30" />
            </div>
        );
    }

    const images = covers.slice(0, 4);

    return (
        <div className="grid aspect-[4/3] grid-cols-2 gap-0.5 bg-panel">
            {images.length === 1 ? (
                <img
                    src={`/images/${images[0]}/medium.jpg`}
                    alt={name}
                    className="col-span-2 row-span-2 h-full w-full object-cover transition duration-700 group-hover:scale-[1.02]"
                />
            ) : (
                images.map((cover, index) => (
                    <img
                        key={`${cover}-${index}`}
                        src={`/images/${cover}/thumb.jpg`}
                        alt=""
                        className={`h-full w-full object-cover transition duration-700 group-hover:scale-[1.02] ${
                            images.length === 3 && index === 0 ? 'row-span-2' : ''
                        }`}
                    />
                ))
            )}
        </div>
    );
}
