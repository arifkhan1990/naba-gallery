import { useEffect } from 'react';
import { Link, usePoll } from '@inertiajs/react';
import { ArrowLeft, CheckCircle2, Clock3, ImageOff, SkipForward, XCircle } from 'lucide-react';

import AdminLayout from '../../../components/admin/AdminLayout';
import StatusPill from '../../../components/admin/StatusPill';
import type { ImportRun, Photo } from '../../../types';
import { formatDate, formatCount, photoAsset, sourceLabel } from '../../../lib/utils';

interface Props {
    import_run: ImportRun;
    photos: Photo[];
}

export default function AdminImportShow({ import_run, photos }: Props) {
    const active = import_run.status === 'queued' || import_run.status === 'running';
    const { start, stop } = usePoll(2500, { only: ['import_run', 'photos'] }, { autoStart: false });

    useEffect(() => {
        if (active) {
            start();
        } else {
            stop();
        }

        return () => stop();
    }, [active, start, stop]);

    const done = import_run.imported_count + import_run.skipped_count + import_run.failed_count;
    const percent = Math.min(100, Math.round((done / Math.max(1, import_run.requested_count)) * 100));

    return (
        <AdminLayout
            title={`Import #${import_run.id}`}
            subtitle={`${sourceLabel(import_run.source)}${import_run.query ? ` · ${import_run.query}` : ''}`}
            actions={
                <Link
                    href="/admin/imports"
                    className="inline-flex h-9 items-center gap-2 rounded-full border border-white/10 px-4 text-xs text-white/55 transition hover:text-white"
                >
                    <ArrowLeft className="size-3.5" />
                    All imports
                </Link>
            }
        >
            <div className="rounded-2xl border border-white/10 bg-white/[0.03] p-5">
                <div className="flex flex-wrap items-center gap-3">
                    <StatusPill status={import_run.status} />
                    <span className="text-xs text-white/35">
                        Requested {import_run.requested_count} · {formatDate(import_run.created_at)}
                    </span>
                    {active && (
                        <span className="ml-auto flex items-center gap-1.5 text-[11px] text-sky-300">
                            <span className="size-1.5 animate-pulse rounded-full bg-sky-400" />
                            Live — refreshing every 2.5s
                        </span>
                    )}
                </div>

                <div className="mt-5 flex items-center gap-4">
                    <div className="h-2 flex-1 overflow-hidden rounded-full bg-white/10">
                        <div
                            className={`h-full rounded-full transition-all duration-500 ${
                                import_run.status === 'failed' ? 'bg-red-400' : 'bg-white/70'
                            }`}
                            style={{ width: `${percent}%` }}
                        />
                    </div>
                    <span className="text-sm font-semibold tabular-nums text-white/70">{percent}%</span>
                </div>

                <div className="mt-5 grid grid-cols-2 gap-3 sm:grid-cols-4">
                    <Count
                        icon={CheckCircle2}
                        label="Imported"
                        value={import_run.imported_count}
                        tone="text-emerald-300"
                    />
                    <Count icon={SkipForward} label="Skipped" value={import_run.skipped_count} tone="text-amber-300" />
                    <Count icon={XCircle} label="Failed" value={import_run.failed_count} tone="text-red-300" />
                    <Count
                        icon={Clock3}
                        label="Remaining"
                        value={Math.max(0, import_run.requested_count - done)}
                        tone="text-white/50"
                    />
                </div>

                {import_run.error && (
                    <div className="mt-5 rounded-xl border border-red-400/20 bg-red-400/5 p-4">
                        <p className="text-[10px] font-semibold uppercase tracking-[0.16em] text-red-300">Last error</p>
                        <p className="mt-1 text-xs leading-relaxed text-red-200/70">{import_run.error}</p>
                    </div>
                )}
            </div>

            <section className="mt-6">
                <div className="mb-3 flex items-center justify-between">
                    <h2 className="text-sm font-semibold">Photographs from this import</h2>
                    <span className="text-[11px] text-white/35">
                        Showing {photos.length} of {formatCount(import_run.imported_count)}
                    </span>
                </div>

                {photos.length === 0 ? (
                    <div className="flex flex-col items-center rounded-2xl border border-dashed border-white/10 px-6 py-16 text-center">
                        <ImageOff className="size-6 text-white/20" />
                        <p className="mt-3 text-sm text-white/35">
                            {active ? 'Photographs will appear here as they finish.' : 'No photographs were imported.'}
                        </p>
                    </div>
                ) : (
                    <div className="grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-4 xl:grid-cols-6">
                        {photos.map((photo) => (
                            <Link
                                key={photo.id}
                                href={`/admin/photos/${photo.id}/edit`}
                                className="group overflow-hidden rounded-xl border border-white/10 bg-white/[0.03]"
                            >
                                <img
                                    src={photoAsset(photo, 'thumb')}
                                    alt={photo.title}
                                    className="aspect-[4/3] w-full object-cover transition duration-500 group-hover:scale-[1.03]"
                                />
                                <div className="p-2.5">
                                    <p className="truncate text-[11px] font-medium text-white/70">{photo.title}</p>
                                    <p className="mt-0.5 truncate text-[10px] text-white/30">
                                        {photo.width} × {photo.height}
                                    </p>
                                </div>
                            </Link>
                        ))}
                    </div>
                )}
            </section>
        </AdminLayout>
    );
}

function Count({
    icon: Icon,
    label,
    value,
    tone,
}: {
    icon: typeof CheckCircle2;
    label: string;
    value: number;
    tone: string;
}) {
    return (
        <div className="rounded-xl border border-white/10 bg-black/20 p-3">
            <div className={`flex items-center gap-1.5 ${tone}`}>
                <Icon className="size-3.5" />
                <span className="text-[10px] font-semibold uppercase tracking-[0.14em]">{label}</span>
            </div>
            <p className="mt-2 font-display text-2xl tabular-nums text-white">{formatCount(value)}</p>
        </div>
    );
}
