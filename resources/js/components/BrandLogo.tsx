import logoDark from '../../images/naba-logo-dark.webp';
import logoLight from '../../images/naba-logo-light.webp';
import { cn } from '../lib/utils';

// The light file swaps only the white strokes to ink; the gold stays identical to the original mark.
const sources = { light: logoLight, dark: logoDark } as const;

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

    if (variant !== 'auto') {
        return (
            <img
                src={sources[variant]}
                alt="Naba Gallery"
                width={600}
                height={201}
                draggable={false}
                className={cn('w-auto shrink-0 select-none', height, className)}
            />
        );
    }

    return (
        <span className={cn('inline-flex shrink-0 items-center', className)}>
            <img
                src={logoLight}
                alt="Naba Gallery"
                width={600}
                height={201}
                draggable={false}
                className={cn('w-auto select-none dark:hidden', height)}
            />
            <img
                src={logoDark}
                alt="Naba Gallery"
                width={600}
                height={201}
                draggable={false}
                className={cn('hidden w-auto select-none dark:block', height)}
            />
        </span>
    );
}
