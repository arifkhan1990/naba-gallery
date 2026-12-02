import { Link, useForm } from '@inertiajs/react';
import { ArrowLeft, ExternalLink, Loader2, Save, Star, Trash2 } from 'lucide-react';

import AdminLayout from '../../../components/admin/AdminLayout';
import type { Photo } from '../../../types';
import { formatDate, photoAsset, sourceLabel } from '../../../lib/utils';

interface Props {
    photo: Photo;
    tag_names: string;
}

export default function AdminPhotoEdit({ photo, tag_names }: Props) {
    const form = useForm({
        title: photo.title,
        description: photo.description ?? '',
        featured: photo.featured,
        tag_names,
    });

    function submit(event: React.FormEvent) {
        event.preventDefault();
        form.put(`/admin/photos/${photo.id}`);
    }

    function destroy() {
        if (!window.confirm('Delete this photograph and all of its stored files?')) {
            return;
        }

        form.delete(`/admin/photos/${photo.id}`);
    }

    return (
        <AdminLayout
            title="Edit photo"
            subtitle={photo.slug}
            actions={
                <Link
                    href="/admin/photos"
                    className="inline-flex h-9 items-center gap-2 rounded-full border border-white/10 px-4 text-xs text-white/55 transition hover:text-white"
                >
                    <ArrowLeft className="size-3.5" />
                    All photos
                </Link>
            }
        >
            <div className="grid gap-6 xl:grid-cols-[1fr_1.2fr]">
                <div className="space-y-4">
                    <div className="overflow-hidden rounded-2xl border border-white/10 bg-white/[0.03]">
                        <img
                            src={photoAsset(photo, 'medium')}
                            alt={photo.title}
                            className="max-h-[520px] w-full object-contain"
                            style={{ backgroundColor: photo.dominant_color }}
                        />
                    </div>

                    <div className="rounded-2xl border border-white/10 bg-white/[0.03] p-4 text-xs">
                        <Info label="Source" value={sourceLabel(photo.source)} />
                        <Info label="Author" value={photo.author} />
                        <Info label="License" value={photo.license} />
                        <Info label="Dimensions" value={`${photo.width} × ${photo.height}`} />
                        <Info label="Created" value={formatDate(photo.created_at)} />
                        <Info label="Checksum" value={`${photo.checksum.slice(0, 18)}…`} />
                        <Info label="Storage" value={photo.storage_path} />
                        <a
                            href={`/photos/${photo.slug}`}
                            target="_blank"
                            rel="noreferrer"
                            className="mt-3 flex h-9 items-center justify-center gap-2 rounded-xl border border-white/10 text-white/60 transition hover:text-white"
                        >
                            View public page
                            <ExternalLink className="size-3.5" />
                        </a>
                    </div>
                </div>

                <form onSubmit={submit} className="space-y-5 rounded-2xl border border-white/10 bg-white/[0.03] p-5">
                    <div>
                        <label
                            htmlFor="title"
                            className="text-[10px] font-semibold uppercase tracking-[0.18em] text-white/40"
                        >
                            Title
                        </label>
                        <input
                            id="title"
                            value={form.data.title}
                            onChange={(event) => form.setData('title', event.target.value)}
                            className="mt-1.5 h-11 w-full rounded-xl border border-white/10 bg-black/20 px-3.5 text-sm outline-none transition focus:border-white/25"
                        />
                        {form.errors.title && <p className="mt-1 text-xs text-red-400">{form.errors.title}</p>}
                    </div>

                    <div>
                        <label
                            htmlFor="description"
                            className="text-[10px] font-semibold uppercase tracking-[0.18em] text-white/40"
                        >
                            Description
                        </label>
                        <textarea
                            id="description"
                            value={form.data.description}
                            onChange={(event) => form.setData('description', event.target.value)}
                            rows={4}
                            className="mt-1.5 w-full resize-y rounded-xl border border-white/10 bg-black/20 px-3.5 py-3 text-sm leading-relaxed outline-none transition focus:border-white/25"
                        />
                        {form.errors.description && (
                            <p className="mt-1 text-xs text-red-400">{form.errors.description}</p>
                        )}
                    </div>

                    <div>
                        <label
                            htmlFor="tags"
                            className="text-[10px] font-semibold uppercase tracking-[0.18em] text-white/40"
                        >
                            Tags
                        </label>
                        <input
                            id="tags"
                            value={form.data.tag_names}
                            onChange={(event) => form.setData('tag_names', event.target.value)}
                            placeholder="landscape, mountains, blue hour"
                            className="mt-1.5 h-11 w-full rounded-xl border border-white/10 bg-black/20 px-3.5 text-sm outline-none transition focus:border-white/25"
                        />
                        <p className="mt-1 text-[11px] text-white/30">Comma-separated. Existing tags are reused.</p>
                        {form.errors.tag_names && <p className="mt-1 text-xs text-red-400">{form.errors.tag_names}</p>}
                    </div>

                    <button
                        type="button"
                        onClick={() => form.setData('featured', !form.data.featured)}
                        className={`flex w-full items-center justify-between rounded-xl border px-4 py-3 text-left transition ${
                            form.data.featured ? 'border-amber-400/30 bg-amber-400/10' : 'border-white/10 bg-black/20'
                        }`}
                    >
                        <span>
                            <span className="flex items-center gap-2 text-sm font-medium">
                                <Star
                                    className={`size-4 ${form.data.featured ? 'fill-amber-300 text-amber-300' : 'text-white/40'}`}
                                />
                                Feature on the home page
                            </span>
                            <span className="mt-1 block text-[11px] text-white/35">
                                Featured photographs appear in the hero collage.
                            </span>
                        </span>
                        <span
                            className={`relative h-6 w-10 rounded-full transition ${
                                form.data.featured ? 'bg-amber-400' : 'bg-white/15'
                            }`}
                        >
                            <span
                                className={`absolute top-0.5 size-5 rounded-full bg-white transition ${
                                    form.data.featured ? 'left-[18px]' : 'left-0.5'
                                }`}
                            />
                        </span>
                    </button>

                    <div className="flex flex-wrap items-center gap-2 border-t border-white/10 pt-4">
                        <button
                            type="submit"
                            disabled={form.processing}
                            className="inline-flex h-10 items-center gap-2 rounded-xl bg-white px-5 text-sm font-semibold text-black transition hover:bg-white/90 disabled:opacity-50"
                        >
                            {form.processing ? (
                                <Loader2 className="size-4 animate-spin" />
                            ) : (
                                <Save className="size-4" />
                            )}
                            Save changes
                        </button>
                        <Link
                            href="/admin/photos"
                            className="inline-flex h-10 items-center rounded-xl border border-white/10 px-5 text-sm text-white/50 transition hover:text-white"
                        >
                            Cancel
                        </Link>
                        <button
                            type="button"
                            onClick={destroy}
                            className="ml-auto inline-flex h-10 items-center gap-2 rounded-xl border border-red-400/20 px-4 text-sm text-red-300/70 transition hover:border-red-400/40 hover:text-red-200"
                        >
                            <Trash2 className="size-4" />
                            Delete
                        </button>
                    </div>
                </form>
            </div>
        </AdminLayout>
    );
}

function Info({ label, value }: { label: string; value: string }) {
    return (
        <div className="flex items-start justify-between gap-4 border-b border-white/5 py-2 last:border-0">
            <span className="shrink-0 text-white/35">{label}</span>
            <span className="truncate text-right text-white/65">{value}</span>
        </div>
    );
}
