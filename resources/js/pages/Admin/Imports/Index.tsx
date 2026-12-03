import { Link, useForm } from '@inertiajs/react';
import { ArrowRight, Loader2, Search, UploadCloud } from 'lucide-react';

import AdminLayout from '../../../components/admin/AdminLayout';
import StatusPill from '../../../components/admin/StatusPill';
import Pagination from '../../../components/Pagination';
import Select from '../../../components/ui/Select';
import type { ImportRun, Paginator, PhotoSource } from '../../../types';
import { formatCount, sourceLabel, timeAgo } from '../../../lib/utils';

interface Props {
    imports: Paginator<ImportRun>;
    sources: Array<{
        value: PhotoSource;
        label: string;
        url: string;
        searchable: boolean;
        configured: boolean;
    }>;
}

export default function AdminImportsIndex({ imports, sources }: Props) {
    const form = useForm({
        source: 'picsum' as PhotoSource,
        query: '',
        requested_count: 20,
    });
    const selectedSource = sources.find((source) => source.value === form.data.source);

    function submit(event: React.FormEvent) {
        event.preventDefault();
        form.post('/admin/imports', { preserveScroll: true });
    }

    return (
        <AdminLayout
            title="Imports"
            subtitle="Bring new photographs into the archive"
            actions={
                <a
                    href={selectedSource?.url ?? 'https://openverse.org'}
                    target="_blank"
                    rel="noreferrer"
                    className="hidden h-9 items-center gap-2 rounded-full border border-white/10 px-4 text-xs text-white/50 transition hover:text-white sm:inline-flex"
                >
                    <Search className="size-3.5" />
                    Browse source
                </a>
            }
        >
            <div className="grid gap-6 xl:grid-cols-[0.75fr_1.25fr]">
                <form onSubmit={submit} className="h-fit rounded-2xl border border-white/10 bg-white/[0.03] p-5">
                    <div className="flex items-center gap-2">
                        <UploadCloud className="size-4 text-white/50" />
                        <h2 className="text-sm font-semibold">Start an import</h2>
                    </div>
                    <p className="mt-1 text-[11px] leading-relaxed text-white/35">
                        Photographs are downloaded, checksummed, and resized in the background.
                    </p>

                    <div className="mt-5 space-y-4">
                        <div>
                            <label className="text-[10px] font-semibold uppercase tracking-[0.18em] text-white/40">
                                Source
                            </label>
                            <Select
                                value={form.data.source}
                                onChange={(value) => form.setData('source', value as PhotoSource)}
                                options={sources.map((source) => ({
                                    value: source.value,
                                    label: source.configured ? source.label : `${source.label} (API key required)`,
                                    disabled: !source.configured,
                                }))}
                                searchable
                                tone="dark"
                                placeholder="Choose a source"
                                ariaLabel="Import source"
                                className="mt-1.5 h-10 w-full rounded-xl border border-white/10 bg-black/20 px-3 text-sm outline-none focus-visible:border-white/25"
                            />
                        </div>

                        <div>
                            <label className="text-[10px] font-semibold uppercase tracking-[0.18em] text-white/40">
                                Search query
                            </label>
                            <input
                                value={form.data.query}
                                onChange={(event) => form.setData('query', event.target.value)}
                                placeholder={
                                    selectedSource?.searchable
                                        ? 'mountains, architecture, portrait…'
                                        : 'Not used by this source'
                                }
                                disabled={!selectedSource?.searchable}
                                className="mt-1.5 h-10 w-full rounded-xl border border-white/10 bg-black/20 px-3 text-sm outline-none placeholder:text-white/25 focus:border-white/25 disabled:opacity-40"
                            />
                            <p className="mt-1 text-[11px] text-white/30">
                                Optional; each source has a sensible default subject.
                            </p>
                            {form.errors.query && <p className="mt-1 text-xs text-red-400">{form.errors.query}</p>}
                        </div>

                        <div>
                            <label className="text-[10px] font-semibold uppercase tracking-[0.18em] text-white/40">
                                How many
                            </label>
                            <input
                                type="number"
                                min={1}
                                max={200}
                                value={form.data.requested_count}
                                onChange={(event) => form.setData('requested_count', Number(event.target.value))}
                                className="mt-1.5 h-10 w-full rounded-xl border border-white/10 bg-black/20 px-3 text-sm tabular-nums outline-none focus:border-white/25"
                            />
                            <p className="mt-1 text-[11px] text-white/30">
                                1–200. Duplicates are skipped automatically.
                            </p>
                            {form.errors.requested_count && (
                                <p className="mt-1 text-xs text-red-400">{form.errors.requested_count}</p>
                            )}
                        </div>

                        <button
                            type="submit"
                            disabled={form.processing}
                            className="inline-flex h-10 w-full items-center justify-center gap-2 rounded-xl bg-white text-sm font-semibold text-black transition hover:bg-white/90 disabled:opacity-50"
                        >
                            {form.processing ? (
                                <Loader2 className="size-4 animate-spin" />
                            ) : (
                                <UploadCloud className="size-4" />
                            )}
                            Queue import
                        </button>
                    </div>
                </form>

                <div className="overflow-hidden rounded-2xl border border-white/10 bg-white/[0.03]">
                    <div className="flex items-center justify-between border-b border-white/10 px-5 py-4">
                        <div>
                            <h2 className="text-sm font-semibold">Import history</h2>
                            <p className="text-[11px] text-white/35">{formatCount(imports.total)} runs recorded</p>
                        </div>
                    </div>

                    <div className="divide-y divide-white/5">
                        {imports.data.map((run) => {
                            const done = run.imported_count + run.skipped_count + run.failed_count;
                            const percent = Math.min(100, Math.round((done / Math.max(1, run.requested_count)) * 100));

                            return (
                                <Link
                                    key={run.id}
                                    href={`/admin/imports/${run.id}`}
                                    className="group block px-5 py-4 transition hover:bg-white/[0.035]"
                                >
                                    <div className="flex flex-wrap items-center gap-2">
                                        <span className="text-xs font-semibold text-white/80">
                                            #{run.id} · {sourceLabel(run.source)}
                                        </span>
                                        {run.query && (
                                            <span className="rounded-full border border-white/10 px-2 py-0.5 text-[10px] text-white/40">
                                                {run.query}
                                            </span>
                                        )}
                                        <StatusPill status={run.status} />
                                        <span className="ml-auto text-[10px] text-white/30">
                                            {timeAgo(run.created_at)}
                                        </span>
                                    </div>

                                    <div className="mt-2 flex items-center gap-3">
                                        <div className="h-1.5 flex-1 overflow-hidden rounded-full bg-white/10">
                                            <div
                                                className={`h-full rounded-full transition-all ${
                                                    run.status === 'failed' ? 'bg-red-400' : 'bg-white/60'
                                                }`}
                                                style={{ width: `${percent}%` }}
                                            />
                                        </div>
                                        <span className="w-20 text-right text-[10px] tabular-nums text-white/35">
                                            {done}/{run.requested_count}
                                        </span>
                                    </div>

                                    <div className="mt-2 flex items-center gap-3 text-[10px] text-white/30">
                                        <span>{run.imported_count} imported</span>
                                        <span>{run.skipped_count} skipped</span>
                                        <span>{run.failed_count} failed</span>
                                        <ArrowRight className="ml-auto size-3 opacity-0 transition group-hover:opacity-100" />
                                    </div>
                                </Link>
                            );
                        })}

                        {imports.data.length === 0 && (
                            <div className="px-6 py-16 text-center text-sm text-white/35">
                                No imports yet. Queue your first batch on the left.
                            </div>
                        )}
                    </div>
                </div>
            </div>

            <Pagination paginator={imports} />
        </AdminLayout>
    );
}
