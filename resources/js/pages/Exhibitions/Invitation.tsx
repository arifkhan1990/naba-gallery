import { Link, useForm } from '@inertiajs/react';
import { ArrowRight, Loader2, Presentation, Users } from 'lucide-react';

import Layout from '../../components/Layout';
import type { Exhibition, ExhibitionMemberView } from '../../types';

interface Props {
    member: ExhibitionMemberView & { exhibition_id: number; invited_by_id: number | null };
    exhibition: Exhibition;
    host_name: string;
    token: string;
    accepted: boolean;
}

export default function ExhibitionInvitation({ exhibition, host_name, token, accepted }: Props) {
    const form = useForm({});

    function accept() {
        form.post(`/exhibitions/invitations/${token}`);
    }

    return (
        <Layout>
            <div className="mx-auto flex w-full max-w-2xl flex-col justify-center px-4 py-20 sm:px-6">
                <div className="rounded-3xl border border-line bg-surface p-6 text-center sm:p-10">
                    <div className="mx-auto flex size-14 items-center justify-center rounded-2xl bg-panel text-accent">
                        <Presentation className="size-6" />
                    </div>
                    <p className="mt-5 text-[10px] font-semibold uppercase tracking-[0.2em] text-muted">
                        Exhibition invitation
                    </p>
                    <h1 className="mt-3 font-display text-4xl leading-tight tracking-tight sm:text-5xl">
                        {exhibition.title}
                    </h1>
                    <p className="mx-auto mt-3 max-w-md text-sm leading-relaxed text-muted">
                        {host_name} invited you to exhibit your own photographs in this room. Accepting adds you as a
                        co-exhibitor; you keep authorship and ownership of everything you contribute.
                    </p>

                    {exhibition.description && (
                        <p className="mx-auto mt-4 max-w-lg rounded-2xl border border-line bg-canvas p-4 text-sm leading-relaxed text-muted">
                            {exhibition.description}
                        </p>
                    )}

                    <div className="mt-6 flex items-center justify-center gap-2 text-xs text-muted">
                        <Users className="size-3.5" />
                        Room hosted by {host_name}
                    </div>

                    {accepted ? (
                        <Link
                            href={`/exhibitions/${exhibition.slug}`}
                            className="mt-7 inline-flex h-11 items-center gap-2 rounded-full bg-ink px-6 text-sm font-semibold text-canvas transition hover:bg-accent hover:text-accent-ink"
                        >
                            Enter the exhibition
                            <ArrowRight className="size-4" />
                        </Link>
                    ) : (
                        <button
                            type="button"
                            onClick={accept}
                            disabled={form.processing}
                            className="mt-7 inline-flex h-11 items-center gap-2 rounded-full bg-accent px-6 text-sm font-semibold text-accent-ink transition hover:bg-ink hover:text-canvas disabled:opacity-50"
                        >
                            {form.processing ? <Loader2 className="size-4 animate-spin" /> : null}
                            Accept and join the room
                        </button>
                    )}
                </div>
            </div>
        </Layout>
    );
}
