import { Link } from '@inertiajs/react';
import {
    ArrowUpRight,
    Copyright,
    Gavel,
    Mail,
    Presentation,
    Scale,
    ShieldAlert,
    ShieldCheck,
    Wallet,
} from 'lucide-react';
import type { LucideIcon } from 'lucide-react';

import Layout from '../../components/Layout';
import { legalNavigation } from '../../lib/legal';

const icons: Record<string, LucideIcon> = {
    '/terms': Scale,
    '/privacy': ShieldCheck,
    '/acceptable-use': ShieldAlert,
    '/copyright': Copyright,
    '/auction-rules': Gavel,
    '/wallet-policy': Wallet,
    '/exhibition-rules': Presentation,
    '/cookies': ShieldCheck,
};

export default function LegalIndex() {
    return (
        <Layout>
            <section className="border-b border-line/60 pb-12 pt-14 lg:pt-20">
                <div className="flex items-center gap-2 text-[10px] font-semibold uppercase tracking-[0.22em] text-muted">
                    <Scale className="size-3.5 text-accent" />
                    Legal & policies
                </div>
                <h1 className="mt-5 max-w-4xl font-display text-5xl leading-[0.95] tracking-tight text-balance sm:text-6xl">
                    Clear rules for a serious gallery.
                </h1>
                <p className="mt-6 max-w-2xl text-base leading-relaxed text-muted">
                    These documents explain your rights and responsibilities when you browse, upload, exhibit, bid, buy,
                    sell, or hold funds on Naba Gallery. They are written to be read, not buried.
                </p>
                <p className="mt-4 text-xs text-muted">Version 1.0 · Effective 3 December 2026</p>
            </section>

            <section className="grid gap-4 py-12 md:grid-cols-2">
                {legalNavigation.map((item, index) => {
                    const Icon = icons[item.href] ?? Scale;

                    return (
                        <Link
                            key={item.href}
                            href={item.href}
                            className="group flex gap-4 rounded-2xl border border-line bg-surface p-5 transition hover:border-ink/25 hover:bg-panel/40"
                        >
                            <span className="flex size-10 shrink-0 items-center justify-center rounded-xl bg-panel text-accent">
                                <Icon className="size-4" />
                            </span>
                            <span className="min-w-0 flex-1">
                                <span className="flex items-start justify-between gap-3">
                                    <span className="font-display text-2xl leading-tight tracking-tight">
                                        {item.label}
                                    </span>
                                    <ArrowUpRight className="mt-1 size-4 shrink-0 text-muted transition group-hover:text-ink" />
                                </span>
                                <span className="mt-2 block text-sm leading-relaxed text-muted">
                                    {item.description}
                                </span>
                                <span className="mt-3 block font-mono text-[10px] uppercase tracking-[0.14em] text-muted/70">
                                    {String(index + 1).padStart(2, '0')} / {item.short}
                                </span>
                            </span>
                        </Link>
                    );
                })}
            </section>

            <section className="grid gap-4 border-t border-line/70 py-12 md:grid-cols-3">
                <div className="rounded-2xl border border-line bg-surface p-5">
                    <ShieldAlert className="size-4 text-accent" />
                    <h2 className="mt-3 font-display text-2xl tracking-tight">Report harmful content</h2>
                    <p className="mt-2 text-sm leading-relaxed text-muted">
                        Report CSAM, threats, harassment, fraud, or other urgent safety issues to{' '}
                        <a
                            href="mailto:abuse@naba.gallery"
                            className="font-medium text-ink underline decoration-line underline-offset-4"
                        >
                            abuse@naba.gallery
                        </a>
                        . If someone is in immediate danger, call 999.
                    </p>
                </div>
                <div className="rounded-2xl border border-line bg-surface p-5">
                    <Copyright className="size-4 text-accent" />
                    <h2 className="mt-3 font-display text-2xl tracking-tight">Report copyright</h2>
                    <p className="mt-2 text-sm leading-relaxed text-muted">
                        Send a notice with the work, URL, and your rights information to{' '}
                        <a
                            href="mailto:copyright@naba.gallery"
                            className="font-medium text-ink underline decoration-line underline-offset-4"
                        >
                            copyright@naba.gallery
                        </a>
                        .
                    </p>
                </div>
                <div className="rounded-2xl border border-line bg-surface p-5">
                    <Mail className="size-4 text-accent" />
                    <h2 className="mt-3 font-display text-2xl tracking-tight">Privacy requests</h2>
                    <p className="mt-2 text-sm leading-relaxed text-muted">
                        Ask for access, correction, deletion, or a copy of your data at{' '}
                        <a
                            href="mailto:privacy@naba.gallery"
                            className="font-medium text-ink underline decoration-line underline-offset-4"
                        >
                            privacy@naba.gallery
                        </a>
                        .
                    </p>
                </div>
            </section>

            <section className="rounded-3xl border border-line bg-ink px-6 py-10 text-canvas sm:px-10">
                <h2 className="max-w-2xl font-display text-3xl tracking-tight sm:text-4xl">The short version.</h2>
                <div className="mt-5 grid gap-4 text-sm leading-relaxed text-canvas/70 sm:grid-cols-3">
                    <p>
                        You must be 18 or older. You own what you upload, but you give us permission to display and
                        process it to run the Platform.
                    </p>
                    <p>
                        No nudity, hate, harassment, stolen work, or illegal content. Bids are binding, funds are held,
                        and sales are recorded.
                    </p>
                    <p>
                        Ownership can transfer; copyright does not. The creator stays the author, and the buyer gets the
                        rights the Platform provides.
                    </p>
                </div>
            </section>
        </Layout>
    );
}
