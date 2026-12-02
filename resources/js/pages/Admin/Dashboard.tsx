import { Link } from '@inertiajs/react';
import {
    ArrowRight,
    ArrowUpRight,
    Download,
    Eye,
    Gavel,
    Heart,
    Images,
    FolderHeart,
    Import,
    Landmark,
    Plus,
    Wallet,
} from 'lucide-react';

import AdminLayout from '../../components/admin/AdminLayout';
import type { AdminStats, ImportRun, Photo } from '../../types';
import { formatCount, formatDate, photoAsset, sourceLabel, timeAgo } from '../../lib/utils';

interface Props {
    stats: AdminStats;
    recent_photos: Photo[];
    recent_imports: ImportRun[];
}

export default function AdminDashboard({ stats, recent_photos, recent_imports }: Props) {
    return (
        <AdminLayout
            title="Overview"
            subtitle="The state of the archive at a glance"
            actions={
                <Link
                    href="/admin/imports"
                    className="inline-flex h-9 items-center gap-2 rounded-full bg-white px-4 text-xs font-semibold text-black transition hover:bg-white/90"
                >
                    <Plus className="size-3.5" />
                    New import
                </Link>
            }
        >
            <div className="grid gap-3 sm:grid-cols-2 xl:grid-cols-3">
                <StatCard icon={Images} label="Photographs" value={stats.photos} />
                <StatCard icon={Eye} label="Total views" value={stats.views} />
                <StatCard icon={Heart} label="Favorites" value={stats.favorites} />
                <StatCard icon={Download} label="Downloads" value={stats.downloads} />
                <StatCard icon={FolderHeart} label="Collections" value={stats.collections} />
                <StatCard icon={Import} label="Import runs" value={stats.imports} />
                <StatCard icon={Gavel} label="Live auctions" value={stats.active_auctions} />
                <StatCard icon={Landmark} label="Platform fees (BDT)" value={Math.round(stats.fees_cents / 100)} />
                <StatCard icon={Wallet} label="Pending payouts" value={stats.pending_payouts} />
            </div>

            <div className="mt-6 grid gap-6 xl:grid-cols-[1.35fr_0.65fr]">
                <section className="overflow-hidden rounded-2xl border border-white/10 bg-white/[0.03]">
                    <div className="flex items-center justify-between border-b border-white/10 px-5 py-4">
                        <div>
                            <h2 className="text-sm font-semibold">Recently imported</h2>
                            <p className="text-[11px] text-white/40">The newest photographs in the archive</p>
                        </div>
                        <Link
                            href="/admin/photos"
                            className="flex items-center gap-1 text-xs text-white/45 transition hover:text-white"
                        >
                            All photos
                            <ArrowRight className="size-3.5" />
                        </Link>
                    </div>

                    {recent_photos.length === 0 ? (
                        <div className="px-5 py-16 text-center text-sm text-white/40">
                            No photographs yet. Start with your first import.
                        </div>
                    ) : (
                        <div className="divide-y divide-white/5">
                            {recent_photos.map((photo) => (
                                <Link
                                    key={photo.id}
                                    href={`/admin/photos/${photo.id}/edit`}
                                    className="group flex items-center gap-4 px-5 py-3 transition hover:bg-white/[0.04]"
                                >
                                    <img
                                        src={photoAsset(photo, 'thumb')}
                                        alt=""
                                        className="h-12 w-16 shrink-0 rounded-lg object-cover"
                                    />
                                    <div className="min-w-0 flex-1">
                                        <p className="truncate text-sm font-medium text-white/85 group-hover:text-white">
                                            {photo.title}
                                        </p>
                                        <p className="mt-0.5 truncate text-[11px] text-white/40">
                                            {photo.author} · {sourceLabel(photo.source)} · {photo.width} ×{' '}
                                            {photo.height}
                                        </p>
                                    </div>
                                    <div className="hidden text-right sm:block">
                                        <p className="text-xs tabular-nums text-white/60">
                                            {formatCount(photo.favorites_count)} saves
                                        </p>
                                        <p className="text-[10px] text-white/30">{timeAgo(photo.created_at)}</p>
                                    </div>
                                    <ArrowUpRight className="size-4 shrink-0 text-white/20 transition group-hover:text-white/60" />
                                </Link>
                            ))}
                        </div>
                    )}
                </section>

                <div className="space-y-6">
                    <section className="rounded-2xl border border-white/10 bg-white/[0.03] p-5">
                        <div className="flex items-center justify-between">
                            <h2 className="text-sm font-semibold">Recent imports</h2>
                            <Link href="/admin/imports" className="text-[11px] text-white/40 hover:text-white">
                                View all
                            </Link>
                        </div>

                        <div className="mt-4 space-y-3">
                            {recent_imports.length === 0 && (
                                <p className="text-xs text-white/35">No imports have run yet.</p>
                            )}
                            {recent_imports.map((run) => (
                                <Link
                                    key={run.id}
                                    href={`/admin/imports/${run.id}`}
                                    className="block rounded-xl border border-white/5 bg-black/20 p-3 transition hover:border-white/15"
                                >
                                    <div className="flex items-center justify-between gap-2">
                                        <span className="text-xs font-medium">
                                            {sourceLabel(run.source)}
                                            {run.query ? ` · ${run.query}` : ''}
                                        </span>
                                        <StatusDot status={run.status} />
                                    </div>
                                    <div className="mt-2 flex items-center justify-between text-[10px] text-white/35">
                                        <span>
                                            {run.imported_count}/{run.requested_count} imported
                                        </span>
                                        <span>{timeAgo(run.created_at)}</span>
                                    </div>
                                </Link>
                            ))}
                        </div>
                    </section>

                    <section className="rounded-2xl border border-white/10 bg-white/[0.03] p-5">
                        <h2 className="text-sm font-semibold">Latest activity</h2>
                        <p className="mt-1 text-[11px] text-white/40">
                            Archive last updated {recent_photos[0] ? formatDate(recent_photos[0].created_at) : '—'}
                        </p>
                        <div className="mt-4 flex gap-2">
                            <Link
                                href="/admin/imports"
                                className="inline-flex h-9 flex-1 items-center justify-center gap-1.5 rounded-xl bg-white text-xs font-semibold text-black"
                            >
                                <Plus className="size-3.5" />
                                Import
                            </Link>
                            <Link
                                href="/"
                                className="inline-flex h-9 flex-1 items-center justify-center gap-1.5 rounded-xl border border-white/10 text-xs font-medium text-white/60 hover:text-white"
                            >
                                View site
                            </Link>
                        </div>
                    </section>
                </div>
            </div>
        </AdminLayout>
    );
}

function StatCard({ icon: Icon, label, value }: { icon: typeof Images; label: string; value: number }) {
    return (
        <div className="rounded-2xl border border-white/10 bg-white/[0.03] p-5">
            <div className="flex items-center gap-2 text-white/35">
                <Icon className="size-3.5" />
                <span className="text-[10px] font-semibold uppercase tracking-[0.16em]">{label}</span>
            </div>
            <p className="mt-3 font-display text-4xl tracking-tight text-white">{formatCount(value)}</p>
        </div>
    );
}

function StatusDot({ status }: { status: ImportRun['status'] }) {
    const colors = {
        queued: 'bg-amber-400',
        running: 'bg-sky-400 animate-pulse',
        completed: 'bg-emerald-400',
        failed: 'bg-red-400',
    };

    return (
        <span className="flex items-center gap-1.5 text-[10px] capitalize text-white/45">
            <span className={`size-1.5 rounded-full ${colors[status]}`} />
            {status}
        </span>
    );
}
