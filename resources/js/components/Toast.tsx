import { useEffect, useState } from 'react';
import { usePage } from '@inertiajs/react';
import { Sparkles } from 'lucide-react';

import type { SharedProps } from '../types';

export default function Toast() {
    const page = usePage();
    const props = page.props as unknown as SharedProps;
    const toast = props.flash?.toast;
    const [message, setMessage] = useState<string | null>(null);

    useEffect(() => {
        if (typeof toast !== 'string' || toast.length === 0) {
            return;
        }

        setMessage(toast);
        const timer = window.setTimeout(() => setMessage(null), 3200);

        return () => window.clearTimeout(timer);
    }, [toast]);

    if (!message) {
        return null;
    }

    return (
        <div className="pointer-events-none fixed inset-x-0 bottom-6 z-[90] flex justify-center px-4">
            <div className="animate-fade-up flex items-center gap-2.5 rounded-full border border-line bg-ink px-4 py-2.5 text-sm font-medium text-canvas shadow-2xl">
                <Sparkles className="size-4 text-accent" />
                {message}
            </div>
        </div>
    );
}
