import { CalendarClock, CheckCircle2, Lock } from 'lucide-react';

import type { ExhibitionPhase } from '../../types';
import { cn } from '../../lib/utils';
import Countdown from './Countdown';

interface Props {
    phase: ExhibitionPhase;
    startsAt?: string | null;
    endsAt?: string | null;
    className?: string;
}

export default function PhaseBadge({ phase, startsAt, endsAt, className }: Props) {
    if (phase === 'live') {
        return (
            <span
                className={cn(
                    'inline-flex items-center gap-1.5 rounded-full bg-red-500/90 px-2.5 py-1 text-[10px] font-semibold uppercase tracking-wide text-white backdrop-blur-md',
                    className,
                )}
            >
                <span className="relative flex size-1.5">
                    <span className="absolute inline-flex size-full animate-ping rounded-full bg-white opacity-75" />
                    <span className="relative inline-flex size-1.5 rounded-full bg-white" />
                </span>
                Live now
                {endsAt && <Countdown to={endsAt} prefix="· closes in " endedLabel="· closing" />}
            </span>
        );
    }

    if (phase === 'upcoming') {
        return (
            <span
                className={cn(
                    'inline-flex items-center gap-1.5 rounded-full bg-black/55 px-2.5 py-1 text-[10px] font-semibold uppercase tracking-wide text-white backdrop-blur-md',
                    className,
                )}
            >
                <CalendarClock className="size-3" />
                Opens
                {startsAt && <Countdown to={startsAt} prefix=" in " endedLabel=" soon" />}
            </span>
        );
    }

    if (phase === 'draft') {
        return (
            <span
                className={cn(
                    'inline-flex items-center gap-1.5 rounded-full bg-amber-400/95 px-2.5 py-1 text-[10px] font-semibold uppercase tracking-wide text-amber-950',
                    className,
                )}
            >
                <Lock className="size-3" />
                Draft
            </span>
        );
    }

    return (
        <span
            className={cn(
                'inline-flex items-center gap-1.5 rounded-full bg-black/55 px-2.5 py-1 text-[10px] font-semibold uppercase tracking-wide text-white/75 backdrop-blur-md',
                className,
            )}
        >
            <CheckCircle2 className="size-3" />
            Ended
        </span>
    );
}
