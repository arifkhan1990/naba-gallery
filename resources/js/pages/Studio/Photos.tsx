import { useEffect, useRef, useState } from 'react';
import { Link, router, useForm } from '@inertiajs/react';
import { Camera, ExternalLink, Gavel, Loader2, Trash2, UploadCloud } from 'lucide-react';

import Layout from '../../components/Layout';
import Pagination from '../../components/Pagination';
import type { MoneySettings, Paginator, Photo } from '../../types';
import { formatDate, photoAsset } from '../../lib/utils';

interface Props {
    photos: Paginator<Photo>;
    deletable_ids: number[];
    viewer_id: number;
    money: MoneySettings;
    min_upload_side: number;
}

export default function StudioPhotos({ photos, deletable_ids, viewer_id, money, min_upload_side }: Props) {
    const [dragging, setDragging] = useState(false);
    const [preview, setPreview] = useState<string | null>(null);
    const [dimensions, setDimensions] = useState<{ width: number; height: number } | null>(null);
    const previewUrl = useRef<string | null>(null);
    const fileInput = useRef<HTMLInputElement>(null);
    const form = useForm<{ photo: File | null; title: string; description: string; tags: string }>({
        photo: null,
        title: '',
        description: '',
        tags: '',
    });

    useEffect(
        () => () => {
            if (previewUrl.current) URL.revokeObjectURL(previewUrl.current);
        },
        [],
    );

    useEffect(() => {
        if (!preview) {
            setDimensions(null);
            return;
        }

        const image = new Image();
        image.onload = () => setDimensions({ width: image.naturalWidth, height: image.naturalHeight });
        image.src = preview;

        return () => {
            image.onload = null;
        };
    }, [preview]);

    const tooSmall =
        dimensions !== null && min_upload_side > 0 && Math.max(dimensions.width, dimensions.height) < min_upload_side;

    function choose(file: File | null) {
        if (previewUrl.current) URL.revokeObjectURL(previewUrl.current);

        previewUrl.current = file ? URL.createObjectURL(file) : null;
        setPreview(previewUrl.current);
        form.setData('photo', file);
    }

    function submit(event: React.FormEvent) {
        event.preventDefault();
        form.post('/studio/photos', {
            forceFormData: true,
            preserveScroll: true,
            onSuccess: () => {
                form.reset();
                choose(null);
                if (fileInput.current) fileInput.current.value = '';
            },
        });
    }

    function remove(slug: string, title: string) {
        if (!window.confirm(`Delete “${title}”? The files are removed from the archive.`)) return;

        router.delete(`/studio/photos/${slug}`, { preserveScroll: true });
    }

    return (
        <Layout wide>
            <section className="mx-auto w-full max-w-[1600px] px-4 pb-10 pt-12 sm:px-6 lg:px-8 lg:pt-16">
                <div className="flex items-center gap-2 text-[10px] font-semibold uppercase tracking-[0.22em] text-muted">
                    <Camera className="size-3.5 text-accent" />
                    Your photography
                </div>
                <h1 className="mt-3 font-display text-5xl tracking-tight sm:text-6xl">Photographs</h1>
                <p className="mt-3 max-w-2xl text-sm leading-relaxed text-muted">
                    Upload the originals you want to exhibit and sell. You keep attribution as the author; buyers
                    receive ownership rights after a settled auction. Files are stored on the gallery disk and processed
                    into web sizes. The platform fee on a settled sale is {money.platform_fee_percent}%.
                </p>

                <form onSubmit={submit} className="mt-8 rounded-3xl border border-line bg-surface p-5 sm:p-6">
                    <div className="grid gap-5 lg:grid-cols-[1fr_1.1fr]">
                        <div
                            onDragOver={(event) => {
                                event.preventDefault();
                                setDragging(true);
                            }}
                            onDragLeave={() => setDragging(false)}
                            onDrop={(event) => {
                                event.preventDefault();
                                setDragging(false);
                                choose(event.dataTransfer.files[0] ?? null);
                            }}
                            onClick={() => {
                                if (fileInput.current) fileInput.current.value = '';
                                fileInput.current?.click();
                            }}
                            className={`relative flex min-h-52 cursor-pointer flex-col items-center justify-center overflow-hidden rounded-2xl border border-dashed px-6 text-center transition ${
                                dragging ? 'border-accent bg-accent/5' : 'border-line bg-canvas hover:border-ink/30'
                            }`}
                        >
                            {preview ? (
                                <>
                                    <img
                                        src={preview}
                                        alt="Selected photograph preview"
                                        className="absolute inset-0 h-full w-full object-contain"
                                    />
                                    <div className="absolute inset-x-0 bottom-0 flex items-center justify-between gap-3 bg-gradient-to-t from-black/75 to-transparent px-4 pb-3 pt-10">
                                        <p className="min-w-0">
                                            <span className="block truncate text-xs font-semibold text-white">
                                                {form.data.photo?.name}
                                            </span>
                                            <span className="mt-0.5 block text-[10px] text-white/70">
                                                {dimensions
                                                    ? `${dimensions.width} × ${dimensions.height} · Click or drop to replace`
                                                    : 'Click or drop to replace'}
                                            </span>
                                        </p>
                                        <UploadCloud className="size-4 shrink-0 text-white" />
                                    </div>
                                </>
                            ) : (
                                <>
                                    <UploadCloud className="size-7 text-accent" />
                                    <p className="mt-3 text-sm font-semibold">Drop a photograph here</p>
                                    <p className="mt-1 text-xs text-muted">
                                        JPEG, PNG, WebP, or GIF · longest side {min_upload_side}px+ · max 20 MB
                                    </p>
                                </>
                            )}
                            <input
                                ref={fileInput}
                                type="file"
                                accept="image/*"
                                onChange={(event) => choose(event.target.files?.[0] ?? null)}
                                className="hidden"
                            />
                        </div>

                        <div className="space-y-3">
                            <Field label="Title" error={form.errors.title}>
                                <input
                                    value={form.data.title}
                                    onChange={(event) => form.setData('title', event.target.value)}
                                    maxLength={140}
                                    placeholder="Harbour at dawn"
                                    className="h-10 w-full rounded-xl border border-line bg-canvas px-3.5 text-sm outline-none transition focus:border-accent"
                                />
                            </Field>
                            <Field label="Description" error={form.errors.description}>
                                <textarea
                                    value={form.data.description}
                                    onChange={(event) => form.setData('description', event.target.value)}
                                    rows={3}
                                    maxLength={2000}
                                    placeholder="Where and when was it made?"
                                    className="w-full resize-y rounded-xl border border-line bg-canvas px-3.5 py-2.5 text-sm outline-none transition focus:border-accent"
                                />
                            </Field>
                            <Field label="Tags" error={form.errors.tags}>
                                <input
                                    value={form.data.tags}
                                    onChange={(event) => form.setData('tags', event.target.value)}
                                    placeholder="coast, morning, film"
                                    className="h-10 w-full rounded-xl border border-line bg-canvas px-3.5 text-sm outline-none transition focus:border-accent"
                                />
                            </Field>

                            {form.errors.photo && <p className="text-xs text-red-500">{form.errors.photo}</p>}
                            {tooSmall && dimensions && (
                                <p className="text-xs text-red-500">
                                    This image is {dimensions.width} × {dimensions.height}; the longest side must be at
                                    least {min_upload_side} pixels.
                                </p>
                            )}

                            <button
                                type="submit"
                                disabled={form.processing || !form.data.photo || tooSmall}
                                className="inline-flex h-10 w-full items-center justify-center gap-2 rounded-xl bg-ink px-5 text-sm font-semibold text-canvas transition hover:bg-accent hover:text-accent-ink disabled:opacity-50"
                            >
                                {form.processing ? (
                                    <Loader2 className="size-4 animate-spin" />
                                ) : (
                                    <UploadCloud className="size-4" />
                                )}
                                Upload photograph
                            </button>
                        </div>
                    </div>
                </form>

                <div className="mt-10 flex items-center justify-between">
                    <h2 className="font-display text-3xl tracking-tight">Your archive</h2>
                    <span className="text-xs text-muted">{photos.total} photographs</span>
                </div>

                {photos.data.length === 0 ? (
                    <div className="mt-4 rounded-3xl border border-dashed border-line bg-surface px-6 py-20 text-center">
                        <Camera className="mx-auto size-8 text-muted/40" />
                        <p className="mt-4 font-display text-2xl">Nothing owned yet</p>
                        <p className="mx-auto mt-2 max-w-md text-sm text-muted">
                            Upload a photograph or win one at auction. Owned works can be exhibited and resold.
                        </p>
                    </div>
                ) : (
                    <div className="mt-4 grid gap-5 sm:grid-cols-2 xl:grid-cols-3">
                        {photos.data.map((photo) => (
                            <article
                                key={photo.id}
                                className="overflow-hidden rounded-2xl border border-line bg-surface"
                            >
                                <Link href={`/photos/${photo.slug}`} className="group block">
                                    <div className="aspect-[4/3] overflow-hidden bg-panel">
                                        <img
                                            src={photoAsset(photo, 'medium')}
                                            alt={photo.title}
                                            className="h-full w-full object-cover transition duration-700 group-hover:scale-[1.03]"
                                        />
                                    </div>
                                </Link>
                                <div className="p-4">
                                    <div className="flex items-start justify-between gap-3">
                                        <div className="min-w-0">
                                            <Link
                                                href={`/photos/${photo.slug}`}
                                                className="line-clamp-1 font-display text-xl hover:text-accent"
                                            >
                                                {photo.title}
                                            </Link>
                                            <p className="mt-1 text-[11px] text-muted">
                                                {photo.width} × {photo.height} · {formatDate(photo.created_at)}
                                            </p>
                                            <p className="mt-1 text-[10px] font-semibold uppercase tracking-[0.14em] text-accent">
                                                {photo.uploaded_by_id === viewer_id
                                                    ? 'Uploaded by you'
                                                    : 'Acquired at auction'}
                                            </p>
                                        </div>
                                        {deletable_ids.includes(photo.id) && (
                                            <button
                                                type="button"
                                                onClick={() => remove(photo.slug, photo.title)}
                                                aria-label="Delete photograph"
                                                className="flex size-8 shrink-0 items-center justify-center rounded-full border border-line text-muted transition hover:border-red-300 hover:text-red-500"
                                            >
                                                <Trash2 className="size-3.5" />
                                            </button>
                                        )}
                                    </div>

                                    <div className="mt-4 flex flex-wrap gap-2">
                                        <Link
                                            href={`/auctions/create?photo_id=${photo.id}`}
                                            className="inline-flex h-8 items-center gap-1.5 rounded-full bg-ink px-3 text-[11px] font-semibold text-canvas transition hover:bg-accent hover:text-accent-ink"
                                        >
                                            <Gavel className="size-3" />
                                            Auction
                                        </Link>
                                        <Link
                                            href={`/photos/${photo.slug}`}
                                            className="inline-flex h-8 items-center gap-1.5 rounded-full border border-line px-3 text-[11px] font-semibold text-muted transition hover:text-ink"
                                        >
                                            <ExternalLink className="size-3" />
                                            View
                                        </Link>
                                    </div>
                                </div>
                            </article>
                        ))}
                    </div>
                )}

                <Pagination paginator={photos} />
            </section>
        </Layout>
    );
}

function Field({ label, error, children }: { label: string; error?: string; children: React.ReactNode }) {
    return (
        <div>
            <label className="text-xs font-semibold text-muted">{label}</label>
            <div className="mt-1.5">{children}</div>
            {error && <p className="mt-1 text-xs text-red-500">{error}</p>}
        </div>
    );
}
