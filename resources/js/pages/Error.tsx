import { Link } from '@inertiajs/react';
import { ArrowLeft, Camera } from 'lucide-react';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    return (
        <div className="flex min-h-screen flex-col items-center justify-center bg-canvas px-6 text-ink">
            <div className="flex size-14 items-center justify-center rounded-2xl bg-panel text-muted">
                <Camera className="size-6" />
            </div>
            <p className="mt-6 font-display text-7xl tracking-tight text-muted/40">{error.status}</p>
            <h1 className="mt-2 font-display text-3xl tracking-tight">This frame is missing</h1>
            <p className="mt-2 max-w-md text-center text-sm leading-relaxed text-muted">{error.message}</p>
            <Link
                href="/"
                className="mt-6 inline-flex h-10 items-center gap-2 rounded-full bg-ink px-5 text-sm font-semibold text-canvas transition hover:bg-accent hover:text-accent-ink"
            >
                <ArrowLeft className="size-4" />
                Back to the gallery
            </Link>
        </div>
    );
}
