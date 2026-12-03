import { useEffect, useState } from 'react';

import { cn } from '../lib/utils';

// The light file swaps only the white strokes to ink; the gold stays identical to the original mark.
const sources = {
    light: '/brand/naba-logo-light.webp',
    dark: '/brand/naba-logo-dark.webp',
} as const;

const heights = {
    sm: 'h-8',
    md: 'h-10',
    lg: 'h-12',
    xl: 'h-16',
} as const;

interface Props {
    size?: keyof typeof heights;
    variant?: 'auto' | 'light' | 'dark';
    className?: string;
}

export default function BrandLogo({ size = 'md', variant = 'auto', className }: Props) {
    const height = heights[size];
    const dark = useIsDark();

    if (variant !== 'auto') {
        return <Logo source={sources[variant]} height={height} className={className} />;
    }

    return (
        <span className={cn('inline-flex shrink-0 items-center', className)}>
            <Logo source={dark ? sources.dark : sources.light} height={height} />
        </span>
    );
}

function Logo({ source, height, className }: { source: string; height: string; className?: string }) {
    return (
        <img
            src={source}
            alt="Naba Gallery"
            width={400}
            height={134}
            draggable={false}
            className={cn('w-auto select-none', height, className)}
        />
    );
}

function useIsDark(): boolean {
    const [dark, setDark] = useState(() => isDark());

    useEffect(() => {
        const observer = new MutationObserver(() => setDark(isDark()));
        observer.observe(document.documentElement, { attributes: true, attributeFilter: ['class'] });

        return () => observer.disconnect();
    }, []);

    return dark;
}

function isDark(): boolean {
    return typeof document !== 'undefined' && document.documentElement.classList.contains('dark');
}
