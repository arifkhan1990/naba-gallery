import { Link } from '@inertiajs/react';
import { ArrowUpRight, Mail, Scale } from 'lucide-react';
import ReactMarkdown from 'react-markdown';
import remarkGfm from 'remark-gfm';

import Layout from '../../components/Layout';
import { legalNavigation } from '../../lib/legal';

import acceptableUse from '../../../../docs/legal/acceptable-use-policy.md?raw';
import auctionRules from '../../../../docs/legal/auction-rules.md?raw';
import cookies from '../../../../docs/legal/cookie-policy.md?raw';
import copyright from '../../../../docs/legal/copyright-and-takedown-policy.md?raw';
import exhibitionRules from '../../../../docs/legal/exhibition-rules.md?raw';
import merchandisePolicy from '../../../../docs/legal/merchandise-and-licensing-policy.md?raw';
import privacy from '../../../../docs/legal/privacy-policy.md?raw';
import terms from '../../../../docs/legal/terms-of-service.md?raw';
import walletPolicy from '../../../../docs/legal/wallet-payments-and-payouts-policy.md?raw';

const documents = {
    terms: { markdown: terms, updated: '3 December 2026' },
    privacy: { markdown: privacy, updated: '3 December 2026' },
    'acceptable-use': { markdown: acceptableUse, updated: '3 December 2026' },
    copyright: { markdown: copyright, updated: '3 December 2026' },
    'auction-rules': { markdown: auctionRules, updated: '3 December 2026' },
    'wallet-policy': { markdown: walletPolicy, updated: '3 December 2026' },
    'merchandise-policy': { markdown: merchandisePolicy, updated: '4 December 2026' },
    'exhibition-rules': { markdown: exhibitionRules, updated: '3 December 2026' },
    cookies: { markdown: cookies, updated: '3 December 2026' },
} as const;

interface Props {
    document: string;
}

export default function LegalDocument({ document }: Props) {
    const doc = documents[document as keyof typeof documents] ?? documents.terms;
    const current = legalNavigation.find((item) => item.href === `/${document}`);

    return (
        <Layout>
            <div className="mx-auto w-full max-w-6xl px-4 pb-20 pt-10 sm:px-6 lg:px-8 lg:pt-14">
                <div className="mb-8 flex flex-wrap items-center gap-x-3 gap-y-1 text-[10px] font-semibold uppercase tracking-[0.18em] text-muted">
                    <span className="inline-flex items-center gap-1.5">
                        <Scale className="size-3.5 text-accent" />
                        Legal document
                    </span>
                    <span className="text-line">/</span>
                    <span>{current?.short ?? 'Policies'}</span>
                    <span className="text-line">/</span>
                    <span>Last updated {doc.updated}</span>
                </div>

                <div className="grid gap-10 lg:grid-cols-[220px_minmax(0,1fr)]">
                    <aside className="hidden lg:block">
                        <div className="sticky top-24">
                            <Link
                                href="/legal"
                                className="text-[11px] font-semibold uppercase tracking-[0.18em] text-muted transition hover:text-ink"
                            >
                                Legal & policies
                            </Link>
                            <nav className="mt-4 flex flex-col gap-0.5 border-l border-line">
                                {legalNavigation.map((item) => {
                                    const active = item.href === `/${document}`;

                                    return (
                                        <Link
                                            key={item.href}
                                            href={item.href}
                                            className={
                                                active
                                                    ? '-ml-px border-l-2 border-accent py-2 pl-3 text-xs font-semibold text-ink'
                                                    : '-ml-px border-l-2 border-transparent py-2 pl-3 text-xs text-muted transition hover:border-line hover:text-ink'
                                            }
                                        >
                                            {item.label}
                                        </Link>
                                    );
                                })}
                            </nav>

                            <div className="mt-7 rounded-2xl border border-line bg-surface p-4">
                                <Mail className="size-4 text-accent" />
                                <p className="mt-3 text-xs font-semibold">Questions about this document?</p>
                                <p className="mt-1 text-[11px] leading-relaxed text-muted">
                                    Write to{' '}
                                    <a
                                        href="mailto:legal@naba.gallery"
                                        className="font-medium text-ink underline decoration-line underline-offset-4"
                                    >
                                        legal@naba.gallery
                                    </a>
                                    . We aim to reply within five business days.
                                </p>
                            </div>
                        </div>
                    </aside>

                    <div className="min-w-0">
                        <div className="mb-6 flex gap-2 overflow-x-auto pb-2 lg:hidden">
                            {legalNavigation.map((item) => {
                                const active = item.href === `/${document}`;

                                return (
                                    <Link
                                        key={item.href}
                                        href={item.href}
                                        className={
                                            active
                                                ? 'shrink-0 rounded-full bg-ink px-3 py-1.5 text-[11px] font-semibold text-canvas'
                                                : 'shrink-0 rounded-full border border-line px-3 py-1.5 text-[11px] font-medium text-muted'
                                        }
                                    >
                                        {item.short}
                                    </Link>
                                );
                            })}
                        </div>

                        <article className="legal-prose">
                            <ReactMarkdown
                                remarkPlugins={[remarkGfm]}
                                components={{
                                    a: ({ href, children }) => {
                                        const external = href?.startsWith('http');

                                        return (
                                            <a
                                                href={href}
                                                target={external ? '_blank' : undefined}
                                                rel={external ? 'noreferrer' : undefined}
                                            >
                                                {children}
                                            </a>
                                        );
                                    },
                                }}
                            >
                                {doc.markdown}
                            </ReactMarkdown>
                        </article>

                        <div className="mt-12 flex flex-wrap items-center justify-between gap-4 border-t border-line pt-6">
                            <Link
                                href="/legal"
                                className="inline-flex items-center gap-2 text-xs font-semibold text-muted transition hover:text-ink"
                            >
                                All legal documents
                            </Link>
                            <a
                                href="mailto:legal@naba.gallery"
                                className="inline-flex items-center gap-1.5 text-xs font-semibold text-muted transition hover:text-ink"
                            >
                                Contact legal
                                <ArrowUpRight className="size-3.5" />
                            </a>
                        </div>
                    </div>
                </div>
            </div>
        </Layout>
    );
}
