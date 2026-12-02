import type { ImportRun } from '../../types';
import { cn } from '../../lib/utils';

export default function StatusPill({ status }: { status: ImportRun['status'] }) {
    const styles = {
        queued: 'border-amber-400/20 bg-amber-400/10 text-amber-300',
        running: 'border-sky-400/20 bg-sky-400/10 text-sky-300',
        completed: 'border-emerald-400/20 bg-emerald-400/10 text-emerald-300',
        failed: 'border-red-400/20 bg-red-400/10 text-red-300',
    };

    return (
        <span
            className={cn(
                'inline-flex items-center gap-1.5 rounded-full border px-2 py-1 text-[10px] font-semibold capitalize',
                styles[status],
            )}
        >
            <span className={cn('size-1.5 rounded-full bg-current', status === 'running' && 'animate-pulse')} />
            {status}
        </span>
    );
}
