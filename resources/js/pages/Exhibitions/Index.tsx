import { useMemo, useState } from 'react';
import { Link, useForm } from '@inertiajs/react';
import { ArrowRight, Gavel, Globe2, Lock, Loader2, Plus, Presentation, Radio, Users } from 'lucide-react';

import Layout from '../../components/Layout';
import PhaseBadge from '../../components/exhibitions/PhaseBadge';
import DateTimePicker from '../../components/ui/DateTimePicker';
import Select from '../../components/ui/Select';
import type { ExhibitionCard, ExhibitionPhase } from '../../types';
import { formatMoney, localInputToIso } from '../../lib/utils';

interface Props {
    exhibitions: ExhibitionCard[];
    viewer: number | null;
}

type PhaseFilter = 'all' | ExhibitionPhase;

export default function ExhibitionsIndex({ exhibitions, viewer }: Props) {
    const [creating, setCreating] = useState(false);
    const [filter, setFilter] = useState<PhaseFilter>('all');
    const liveCount = exhibitions.filter((exhibition) => exhibition.phase === 'live').length;
    const filters = useMemo(
        () =>
            [
                { value: 'all' as const, label: 'All rooms', count: exhibitions.length },
                { value: 'live' as const, label: 'Live now', count: liveCount },
                {
                    value: 'upcoming' as const,
                    label: 'Upcoming',
                    count: exhibitions.filter((exhibition) => exhibition.phase === 'upcoming').length,
                },
                {
                    value: 'ended' as const,
                    label: 'Ended',
                    count: exhibitions.filter((exhibition) => exhibition.phase === 'ended').length,
                },
            ].filter((entry) => entry.value === 'all' || entry.count > 0),
        [exhibitions, liveCount],
    );
    const visible = filter === 'all' ? exhibitions : exhibitions.filter((exhibition) => exhibition.phase === filter);
    const form = useForm({
        title: '',
        description: '',
        visibility: 'public',
        starts_at: '',
        ends_at: '',
    });

    function submit(event: React.FormEvent) {
        event.preventDefault();
        form.transform((data) => ({
            ...data,
            starts_at: localInputToIso(data.starts_at),
            ends_at: localInputToIso(data.ends_at),
        }));
        form.post('/exhibitions', {
            preserveScroll: true,
            onSuccess: () => {
                form.reset();
                setCreating(false);
            },
        });
    }

    return (
        <Layout wide>
            <section className="mx-auto w-full max-w-[1600px] px-4 pb-10 pt-12 sm:px-6 lg:px-8 lg:pt-16">
                <div className="flex flex-col justify-between gap-6 sm:flex-row sm:items-end">
                    <div>
                        <div className="flex items-center gap-2 text-[10px] font-semibold uppercase tracking-[0.22em] text-muted">
                            <Presentation className="size-3.5 text-accent" />
                            Rooms
                        </div>
                        <h1 className="mt-3 font-display text-5xl tracking-tight sm:text-6xl">Exhibitions</h1>
                        <p className="mt-3 max-w-2xl text-sm leading-relaxed text-muted">
                            A room is shared. Invite other photographers and collectors to exhibit their own work beside
                            yours, then let visitors bid on ownership in timed auctions.
                        </p>
                        {liveCount > 0 && (
                            <p className="mt-4 inline-flex items-center gap-2 rounded-full border border-red-300/40 bg-red-50 px-3 py-1.5 text-xs font-semibold text-red-700 dark:bg-red-950/30 dark:text-red-300">
                                <Radio className="size-3.5" />
                                {liveCount} exhibition{liveCount === 1 ? '' : 's'} open right now
                            </p>
                        )}
                    </div>

                    {viewer && (
                        <button
                            type="button"
                            onClick={() => setCreating((open) => !open)}
                            className="inline-flex h-10 w-fit items-center gap-2 rounded-full bg-ink px-4 text-sm font-semibold text-canvas transition hover:bg-accent hover:text-accent-ink"
                        >
                            <Plus className="size-4" />
                            New exhibition
                        </button>
                    )}
                </div>

                {creating && (
                    <form
                        onSubmit={submit}
                        className="animate-fade-up mt-6 rounded-3xl border border-line bg-surface p-5 sm:p-6"
                    >
                        <div className="grid gap-3 sm:grid-cols-2">
                            <Field label="Title" error={form.errors.title}>
                                <input
                                    value={form.data.title}
                                    onChange={(event) => form.setData('title', event.target.value)}
                                    placeholder="Coastal Light"
                                    maxLength={140}
                                    className="h-10 w-full rounded-xl border border-line bg-canvas px-3.5 text-sm outline-none transition focus:border-accent"
                                />
                            </Field>
                            <Field label="Visibility" error={form.errors.visibility}>
                                <Select
                                    value={form.data.visibility}
                                    onChange={(value) => form.setData('visibility', value)}
                                    options={[
                                        { value: 'public', label: 'Public after publishing' },
                                        { value: 'private', label: 'Private (members only)' },
                                    ]}
                                    ariaLabel="Visibility"
                                    className="h-10 w-full rounded-xl border border-line bg-canvas px-3.5 text-sm outline-none transition focus-visible:border-accent"
                                />
                            </Field>
                            <Field label="Description" error={form.errors.description}>
                                <textarea
                                    value={form.data.description}
                                    onChange={(event) => form.setData('description', event.target.value)}
                                    rows={3}
                                    maxLength={2000}
                                    placeholder="What holds the room together?"
                                    className="w-full resize-y rounded-xl border border-line bg-canvas px-3.5 py-2.5 text-sm outline-none transition focus:border-accent"
                                />
                            </Field>
                            <div className="grid gap-3">
                                <Field label="Opens" error={form.errors.starts_at}>
                                    <DateTimePicker
                                        value={form.data.starts_at}
                                        onChange={(value) => form.setData('starts_at', value)}
                                        placeholder="Pick a start time"
                                        ariaLabel="Opens"
                                        className="h-10 w-full rounded-xl border border-line bg-canvas px-3.5 text-sm outline-none transition focus-visible:border-accent"
                                    />
                                </Field>
                                <Field label="Closes" error={form.errors.ends_at}>
                                    <DateTimePicker
                                        value={form.data.ends_at}
                                        onChange={(value) => form.setData('ends_at', value)}
                                        placeholder="Pick an end time"
                                        ariaLabel="Closes"
                                        className="h-10 w-full rounded-xl border border-line bg-canvas px-3.5 text-sm outline-none transition focus-visible:border-accent"
                                    />
                                </Field>
                            </div>
                        </div>
                        <button
                            type="submit"
                            disabled={form.processing}
                            className="mt-4 inline-flex h-10 items-center gap-2 rounded-xl bg-accent px-5 text-sm font-semibold text-accent-ink transition disabled:opacity-50"
                        >
                            {form.processing ? <Loader2 className="size-4 animate-spin" /> : null}
                            Create draft room
                        </button>
                    </form>
                )}
            </section>

            <section className="mx-auto w-full max-w-[1600px] px-4 pb-12 sm:px-6 lg:px-8">
                {exhibitions.length > 0 && (
                    <div className="mb-5 flex flex-wrap items-center gap-2">
                        {filters.map((entry) => (
                            <button
                                key={entry.value}
                                type="button"
                                onClick={() => setFilter(entry.value)}
                                className={`inline-flex h-8 items-center gap-1.5 rounded-full border px-3 text-xs font-semibold transition ${
                                    filter === entry.value
                                        ? 'border-ink bg-ink text-canvas'
                                        : 'border-line bg-surface text-muted hover:border-ink/30 hover:text-ink'
                                }`}
                            >
                                {entry.label}
                                <span className="text-[10px] opacity-60">{entry.count}</span>
                            </button>
                        ))}
                    </div>
                )}
                {visible.length === 0 ? (
                    <div className="rounded-3xl border border-dashed border-line bg-surface px-6 py-24 text-center">
                        <Presentation className="mx-auto size-10 text-muted/30" />
                        <h2 className="mt-5 font-display text-3xl">
                            {exhibitions.length === 0 ? 'No rooms yet' : 'Nothing in this view'}
                        </h2>
                        <p className="mx-auto mt-2 max-w-md text-sm leading-relaxed text-muted">
                            {exhibitions.length === 0
                                ? viewer
                                    ? 'Create the first exhibition, add photographs you own, then invite a co-exhibitor.'
                                    : 'Sign in to open a room of your own.'
                                : 'Try another filter, or open a room that is live now.'}
                        </p>
                        {exhibitions.length === 0 && !viewer && (
                            <Link href="/login" className="mt-5 inline-flex text-sm font-semibold text-accent">
                                Sign in to exhibit →
                            </Link>
                        )}
                    </div>
                ) : (
                    <div className="grid gap-5 sm:grid-cols-2 xl:grid-cols-3">
                        {visible.map((exhibition) => (
                            <article
                                key={exhibition.id}
                                className="group overflow-hidden rounded-2xl border border-line bg-surface"
                            >
                                <Link href={`/exhibitions/${exhibition.slug}`} className="block">
                                    <div className="relative aspect-[16/10] bg-panel">
                                        {exhibition.cover ? (
                                            <img
                                                src={`/images/${exhibition.cover}/medium.jpg`}
                                                alt={exhibition.title}
                                                className="h-full w-full object-cover transition duration-700 group-hover:scale-[1.03]"
                                            />
                                        ) : (
                                            <div className="flex h-full items-center justify-center">
                                                <Presentation className="size-10 text-muted/25" />
                                            </div>
                                        )}
                                        <PhaseBadge
                                            phase={exhibition.phase}
                                            startsAt={exhibition.starts_at}
                                            endsAt={exhibition.ends_at}
                                            className="absolute left-3 top-3"
                                        />
                                        {exhibition.live_auctions_count > 0 && (
                                            <span className="absolute right-3 top-3 inline-flex items-center gap-1 rounded-full bg-black/55 px-2.5 py-1 text-[10px] font-semibold text-white backdrop-blur-md">
                                                <Gavel className="size-3" />
                                                {exhibition.live_auctions_count} auction
                                                {exhibition.live_auctions_count === 1 ? '' : 's'}
                                            </span>
                                        )}
                                    </div>
                                </Link>
                                <div className="p-4">
                                    <div className="flex items-start justify-between gap-3">
                                        <div className="min-w-0">
                                            <Link
                                                href={`/exhibitions/${exhibition.slug}`}
                                                className="line-clamp-1 font-display text-2xl tracking-tight transition hover:text-accent"
                                            >
                                                {exhibition.title}
                                            </Link>
                                            <p className="mt-1 text-xs text-muted">Hosted by {exhibition.host_name}</p>
                                        </div>
                                        <span className="flex size-7 shrink-0 items-center justify-center rounded-full border border-line text-muted">
                                            {exhibition.visibility === 'public' ? (
                                                <Globe2 className="size-3.5" />
                                            ) : (
                                                <Lock className="size-3.5" />
                                            )}
                                        </span>
                                    </div>
                                    {exhibition.description && (
                                        <p className="mt-3 line-clamp-2 text-xs leading-relaxed text-muted">
                                            {exhibition.description}
                                        </p>
                                    )}
                                    {exhibition.live_auctions_count > 0 && (
                                        <p className="mt-3 inline-flex items-center gap-1.5 rounded-full bg-accent/10 px-2.5 py-1 text-[10px] font-semibold text-accent">
                                            <Gavel className="size-3" />
                                            {formatMoney(exhibition.current_bid_total_cents)} on the table across{' '}
                                            {exhibition.live_auctions_count} auction
                                            {exhibition.live_auctions_count === 1 ? '' : 's'}
                                        </p>
                                    )}
                                    <div className="mt-4 flex items-center justify-between text-[11px] text-muted">
                                        <span className="flex items-center gap-1.5">
                                            <Users className="size-3.5" />
                                            {exhibition.members_count} member{exhibition.members_count === 1 ? '' : 's'}{' '}
                                            · {exhibition.items_count} work{exhibition.items_count === 1 ? '' : 's'}
                                        </span>
                                        <Link
                                            href={`/exhibitions/${exhibition.slug}`}
                                            className="inline-flex items-center gap-1 font-semibold text-accent"
                                        >
                                            Enter
                                            <ArrowRight className="size-3.5" />
                                        </Link>
                                    </div>
                                </div>
                            </article>
                        ))}
                    </div>
                )}
            </section>
        </Layout>
    );
}

function Field({ label, error, children }: { label: string; error?: string; children: React.ReactNode }) {
    return (
        <div>
            <label className="text-xs font-semibold text-muted">{label}</label>
            <div className="mt-1.5">{children}</div>
            {error && <p className="mt-1 text-xs text-red-500">{error}</p>}
        </div>
    );
}
