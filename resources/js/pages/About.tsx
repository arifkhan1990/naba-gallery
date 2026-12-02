import { Link } from '@inertiajs/react';
import { ArrowUpRight, Camera, Database, Download, Eye, Heart, Sparkles } from 'lucide-react';

import Layout from '../components/Layout';
import type { PhotoSource } from '../types';
import { formatCount, sourceLabel } from '../lib/utils';

interface SourceInfo {
    value: PhotoSource;
    name: string;
    url: string;
    photos: number;
    license: string;
    description: string;
}

interface Props {
    stats: { photos: number; views: number; favorites: number };
    sources: SourceInfo[];
}

export default function About({ stats, sources }: Props) {
    return (
        <Layout>
            <section className="border-b border-line/60 pb-14 pt-14 lg:pt-20">
                <div className="flex items-center gap-2 text-[10px] font-semibold uppercase tracking-[0.22em] text-muted">
                    <Sparkles className="size-3.5 text-accent" />
                    About the archive
                </div>
                <h1 className="mt-5 max-w-4xl font-display text-5xl leading-[0.95] tracking-tight text-balance sm:text-6xl lg:text-7xl">
                    A quiet home for photographs found in the open.
                </h1>
                <p className="mt-6 max-w-2xl text-base leading-relaxed text-muted">
                    Naba Gallery collects openly licensed photographs, downloads the originals, and builds a fast,
                    thoughtful place to browse them. No feed, no noise — just images, context, and credit.
                </p>

                <div className="mt-10 grid max-w-2xl grid-cols-3 gap-4 border-t border-line pt-6">
                    <Metric icon={Camera} value={stats.photos} label="Photographs" />
                    <Metric icon={Eye} value={stats.views} label="Views" />
                    <Metric icon={Heart} value={stats.favorites} label="Saves" />
                </div>
            </section>

            <section className="grid gap-10 py-14 lg:grid-cols-[0.9fr_1.1fr]">
                <div>
                    <h2 className="font-display text-4xl tracking-tight">How it works</h2>
                    <p className="mt-4 text-sm leading-relaxed text-muted">
                        Every image is imported, verified, resized into three web-friendly variants, and stored with its
                        source and license. The gallery only shows images we can credit properly.
                    </p>
                </div>

                <div className="grid gap-4 sm:grid-cols-3">
                    <Step
                        icon={Database}
                        number="01"
                        title="Collect"
                        body="Picsum, Openverse, Wikimedia Commons, and open museum archives provide a steady stream of high-resolution photography."
                    />
                    <Step
                        icon={Download}
                        number="02"
                        title="Preserve"
                        body="Originals are downloaded, checksummed, and resized into thumb, medium, and large versions."
                    />
                    <Step
                        icon={Camera}
                        number="03"
                        title="Present"
                        body="A masonry archive with search, color and orientation filters, favorites, and collections."
                    />
                </div>
            </section>

            <section className="border-t border-line/70 py-14">
                <div className="flex items-end justify-between gap-4">
                    <div>
                        <h2 className="font-display text-4xl tracking-tight">Sources</h2>
                        <p className="mt-2 text-sm text-muted">
                            Photos remain the work of their creators. Follow each credit to the original.
                        </p>
                    </div>
                </div>

                <div className="mt-8 grid gap-4 md:grid-cols-2">
                    {sources.map((source) => (
                        <div key={source.value} className="rounded-2xl border border-line bg-surface p-6">
                            <div className="flex items-start justify-between gap-4">
                                <div>
                                    <p className="text-[10px] font-semibold uppercase tracking-[0.2em] text-muted">
                                        {source.license}
                                    </p>
                                    <h3 className="mt-1 font-display text-3xl tracking-tight">{source.name}</h3>
                                </div>
                                <a
                                    href={source.url}
                                    target="_blank"
                                    rel="noreferrer"
                                    className="flex size-9 items-center justify-center rounded-full border border-line text-muted transition hover:text-ink"
                                    aria-label={`Open ${sourceLabel(source.value)}`}
                                >
                                    <ArrowUpRight className="size-4" />
                                </a>
                            </div>
                            <p className="mt-4 text-sm leading-relaxed text-muted">{source.description}</p>
                            <p className="mt-5 font-display text-2xl">{formatCount(source.photos)}</p>
                            <p className="text-[10px] uppercase tracking-[0.16em] text-muted">photographs</p>
                        </div>
                    ))}
                </div>
            </section>

            <section className="rounded-3xl border border-line bg-ink px-6 py-12 text-canvas sm:px-10">
                <div className="max-w-2xl">
                    <h2 className="font-display text-4xl tracking-tight">Keep looking closely.</h2>
                    <p className="mt-3 text-sm leading-relaxed text-canvas/65">
                        The archive grows through the admin import panel. If you are the curator, sign in to pull a
                        batch from Wikimedia Commons, a museum collection, NASA, or search Openverse for a subject.
                    </p>
                    <div className="mt-6 flex flex-wrap gap-3">
                        <Link
                            href="/"
                            className="inline-flex h-10 items-center rounded-full bg-canvas px-5 text-sm font-semibold text-ink transition hover:bg-accent hover:text-accent-ink"
                        >
                            Browse photographs
                        </Link>
                        <Link
                            href="/admin"
                            className="inline-flex h-10 items-center rounded-full border border-canvas/20 px-5 text-sm font-medium text-canvas/80 transition hover:border-canvas/50 hover:text-canvas"
                        >
                            Curator sign in
                        </Link>
                    </div>
                </div>
            </section>
        </Layout>
    );
}

function Metric({ icon: Icon, value, label }: { icon: typeof Camera; value: number; label: string }) {
    return (
        <div>
            <div className="flex items-center gap-1.5 text-muted">
                <Icon className="size-3.5" />
                <span className="text-[10px] font-semibold uppercase tracking-[0.16em]">{label}</span>
            </div>
            <p className="mt-1 font-display text-3xl tracking-tight">{formatCount(value)}</p>
        </div>
    );
}

function Step({
    icon: Icon,
    number,
    title,
    body,
}: {
    icon: typeof Database;
    number: string;
    title: string;
    body: string;
}) {
    return (
        <div className="rounded-2xl border border-line bg-surface p-5">
            <div className="flex items-center justify-between">
                <Icon className="size-4 text-accent" />
                <span className="font-display text-lg text-muted/50">{number}</span>
            </div>
            <h3 className="mt-6 font-display text-xl">{title}</h3>
            <p className="mt-2 text-xs leading-relaxed text-muted">{body}</p>
        </div>
    );
}
