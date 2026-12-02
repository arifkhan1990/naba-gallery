import { useState } from 'react';
import { router } from '@inertiajs/react';
import { Heart, Loader2 } from 'lucide-react';

import { cn } from '../../lib/utils';

interface Props {
    photoSlug: string;
    favorited: boolean;
    className?: string;
    size?: 'sm' | 'md' | 'lg';
    label?: boolean;
    tone?: 'overlay' | 'surface';
}

export default function FavoriteButton({
    photoSlug,
    favorited,
    className,
    size = 'md',
    label = false,
    tone = 'overlay',
}: Props) {
    const [busy, setBusy] = useState(false);

    function toggle() {
        if (busy) return;

        const options = {
            preserveScroll: true,
            preserveState: true,
            only: ['favorite_ids'],
            onStart: () => setBusy(true),
            onFinish: () => setBusy(false),
        };

        if (favorited) {
            router.delete(`/photos/${photoSlug}/favorites`, options);
        } else {
            router.post(`/photos/${photoSlug}/favorites`, {}, options);
        }
    }

    const iconSize = size === 'sm' ? 'size-3.5' : size === 'lg' ? 'size-5' : 'size-4';
    const buttonSize = size === 'sm' ? 'size-8' : size === 'lg' ? 'size-11' : 'size-9';

    return (
        <button
            type="button"
            onClick={toggle}
            aria-label={favorited ? 'Remove from favorites' : 'Save to favorites'}
            aria-pressed={favorited}
            className={cn(
                'inline-flex items-center justify-center gap-2 rounded-full border backdrop-blur-md transition active:scale-95',
                label ? 'h-9 px-4' : buttonSize,
                favorited
                    ? 'border-accent/40 bg-accent text-accent-ink'
                    : tone === 'surface'
                      ? 'border-line bg-surface text-ink hover:bg-panel'
                      : 'border-white/20 bg-black/30 text-white hover:bg-black/50',
                className,
            )}
        >
            {busy ? (
                <Loader2 className={cn(iconSize, 'animate-spin')} />
            ) : (
                <Heart className={cn(iconSize, favorited && 'fill-current')} />
            )}
            {label && <span className="text-xs font-semibold">{favorited ? 'Saved' : 'Save'}</span>}
        </button>
    );
}
