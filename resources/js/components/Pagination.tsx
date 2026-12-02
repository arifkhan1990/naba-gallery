import { Link } from '@inertiajs/react';

import type { Paginator } from '../types';
import { cn } from '../lib/utils';

interface Props {
    paginator: Paginator<unknown>;
}

export default function Pagination({ paginator }: Props) {
    if (paginator.last_page <= 1) {
        return null;
    }

    return (
        <nav className="mt-6 flex flex-wrap items-center justify-center gap-1.5" aria-label="Pagination">
            {paginator.links.map((link, index) => {
                const label = link.label.replace('&laquo; Previous', 'Previous').replace('Next &raquo;', 'Next');

                if (!link.url) {
                    return (
                        <span
                            key={`${link.label}-${index}`}
                            className="rounded-full border border-line px-3 py-1.5 text-xs text-muted/40"
                        >
                            {label}
                        </span>
                    );
                }

                return (
                    <Link
                        key={`${link.label}-${index}`}
                        href={link.url}
                        preserveScroll
                        className={cn(
                            'rounded-full border px-3 py-1.5 text-xs font-medium transition',
                            link.active
                                ? 'border-ink bg-ink text-canvas'
                                : 'border-line bg-surface text-muted hover:border-ink/30 hover:text-ink',
                        )}
                    >
                        {label}
                    </Link>
                );
            })}
        </nav>
    );
}
