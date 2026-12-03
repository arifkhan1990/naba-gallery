import { useState } from 'react';
import { Link, router } from '@inertiajs/react';
import { ExternalLink, Pencil, Plus, Search, Trash2 } from 'lucide-react';

import AdminLayout from '../../../components/admin/AdminLayout';
import Pagination from '../../../components/Pagination';
import Select from '../../../components/ui/Select';
import type { Filters, Paginator, Photo } from '../../../types';
import { formatCount, photoAsset, photoSources, sourceLabel } from '../../../lib/utils';

interface Props {
    photos: Paginator<Photo>;
    filters: Filters;
}

export default function AdminPhotosIndex({ photos, filters }: Props) {
    const [search, setSearch] = useState(filters.search ?? '');
    const [source, setSource] = useState(filters.source ?? '');

    function submit(event: React.FormEvent) {
        event.preventDefault();

        const query: Record<string, string> = {};
        if (search.trim()) query.search = search.trim();
        if (source) query.source = source;

        router.get('/admin/photos', query, { preserveState: true, preserveScroll: true });
    }

    function destroy(photo: Photo) {
        if (!window.confirm(`Delete “${photo.title}”? This removes the files and record.`)) {
            return;
        }

        router.delete(`/admin/photos/${photo.id}`, { preserveScroll: true });
    }

    return (
        <AdminLayout
            title="Photos"
            subtitle={`${photos.total} photographs in the archive`}
            actions={
                <Link
                    href="/admin/imports"
                    className="inline-flex h-9 items-center gap-2 rounded-full bg-white px-4 text-xs font-semibold text-black transition hover:bg-white/90"
                >
                    <Plus className="size-3.5" />
                    Import
                </Link>
            }
        >
            <form onSubmit={submit} className="mb-4 flex flex-col gap-2 sm:flex-row">
                <div className="relative flex-1">
                    <Search className="pointer-events-none absolute left-3 top-1/2 size-4 -translate-y-1/2 text-white/30" />
                    <input
                        value={search}
                        onChange={(event) => setSearch(event.target.value)}
                        placeholder="Search title, description, author…"
                        className="h-10 w-full rounded-xl border border-white/10 bg-white/5 pl-10 pr-3 text-sm outline-none placeholder:text-white/25 focus:border-white/25"
                    />
                </div>
                <Select
                    value={source}
                    onChange={setSource}
                    options={[
                        { value: '', label: 'All sources' },
                        ...photoSources.map((entry) => ({ value: entry.value, label: entry.label })),
                    ]}
                    tone="dark"
                    placeholder="All sources"
                    ariaLabel="Filter by source"
                    className="h-10 rounded-xl border border-white/10 bg-white/5 px-3 text-sm outline-none focus-visible:border-white/25"
                />
                <button
                    type="submit"
                    className="h-10 rounded-xl bg-white px-5 text-sm font-semibold text-black transition hover:bg-white/90"
                >
                    Filter
                </button>
            </form>

            <div className="overflow-x-auto rounded-2xl border border-white/10 bg-white/[0.03]">
                <table className="w-full min-w-[820px] text-left text-sm">
                    <thead className="border-b border-white/10 text-[10px] uppercase tracking-[0.14em] text-white/35">
                        <tr>
                            <th className="px-4 py-3 font-medium">Photo</th>
                            <th className="px-4 py-3 font-medium">Source</th>
                            <th className="px-4 py-3 font-medium">Size</th>
                            <th className="px-4 py-3 font-medium">Saves</th>
                            <th className="px-4 py-3 font-medium">Status</th>
                            <th className="px-4 py-3 text-right font-medium">Actions</th>
                        </tr>
                    </thead>
                    <tbody className="divide-y divide-white/5">
                        {photos.data.map((photo) => (
                            <tr key={photo.id} className="group transition hover:bg-white/[0.03]">
                                <td className="px-4 py-3">
                                    <div className="flex items-center gap-3">
                                        <img
                                            src={photoAsset(photo, 'thumb')}
                                            alt=""
                                            className="h-11 w-14 shrink-0 rounded-lg object-cover"
                                        />
                                        <div className="min-w-0">
                                            <p className="max-w-[280px] truncate font-medium text-white/85">
                                                {photo.title}
                                            </p>
                                            <p className="max-w-[280px] truncate text-[11px] text-white/35">
                                                {photo.author}
                                            </p>
                                        </div>
                                    </div>
                                </td>
                                <td className="px-4 py-3">
                                    <span className="rounded-full border border-white/10 px-2 py-1 text-[10px] text-white/55">
                                        {sourceLabel(photo.source)}
                                    </span>
                                </td>
                                <td className="px-4 py-3 text-xs tabular-nums text-white/45">
                                    {photo.width} × {photo.height}
                                </td>
                                <td className="px-4 py-3 text-xs tabular-nums text-white/45">
                                    {formatCount(photo.favorites_count)}
                                </td>
                                <td className="px-4 py-3">
                                    {photo.featured ? (
                                        <span className="rounded-full bg-amber-400/15 px-2 py-1 text-[10px] font-medium text-amber-300">
                                            Featured
                                        </span>
                                    ) : (
                                        <span className="text-[10px] text-white/30">Standard</span>
                                    )}
                                </td>
                                <td className="px-4 py-3">
                                    <div className="flex items-center justify-end gap-1">
                                        <a
                                            href={`/photos/${photo.slug}`}
                                            target="_blank"
                                            rel="noreferrer"
                                            className="flex size-8 items-center justify-center rounded-lg text-white/35 transition hover:bg-white/10 hover:text-white"
                                            aria-label="View photo"
                                        >
                                            <ExternalLink className="size-3.5" />
                                        </a>
                                        <Link
                                            href={`/admin/photos/${photo.id}/edit`}
                                            className="flex size-8 items-center justify-center rounded-lg text-white/35 transition hover:bg-white/10 hover:text-white"
                                            aria-label="Edit photo"
                                        >
                                            <Pencil className="size-3.5" />
                                        </Link>
                                        <button
                                            type="button"
                                            onClick={() => destroy(photo)}
                                            className="flex size-8 items-center justify-center rounded-lg text-white/35 transition hover:bg-red-500/10 hover:text-red-300"
                                            aria-label="Delete photo"
                                        >
                                            <Trash2 className="size-3.5" />
                                        </button>
                                    </div>
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </table>

                {photos.data.length === 0 && (
                    <div className="px-6 py-16 text-center text-sm text-white/40">
                        No photographs match this search.
                    </div>
                )}
            </div>

            <Pagination paginator={photos} />
        </AdminLayout>
    );
}
