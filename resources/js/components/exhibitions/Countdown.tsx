import { useEffect, useState } from 'react';

import { cn, timeLeft } from '../../lib/utils';

interface Props {
    to: string | null;
    prefix?: string;
    endedLabel?: string;
    className?: string;
}

export default function Countdown({ to, prefix = '', endedLabel = 'Ended', className }: Props) {
    const [now, setNow] = useState(() => Date.now());

    useEffect(() => {
        const timer = window.setInterval(() => setNow(Date.now()), 1_000);

        return () => window.clearInterval(timer);
    }, []);

    if (!to) return null;

    const ended = new Date(to).getTime() <= now;

    return (
        <span className={cn('tabular-nums', className)}>{ended ? endedLabel : `${prefix}${timeLeft(to, now)}`}</span>
    );
}
