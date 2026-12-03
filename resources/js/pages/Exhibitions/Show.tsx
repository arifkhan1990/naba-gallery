import { useMemo, useState } from 'react';
import { Link, router, useForm, usePage } from '@inertiajs/react';
import {
    CalendarDays,
    Eye,
    Gavel,
    Globe2,
    Loader2,
    Lock,
    Plus,
    Send,
    Sparkles,
    Trash2,
    TrendingUp,
    Trophy,
    Users,
} from 'lucide-react';

import Layout from '../../components/Layout';
import AuctionPanel from '../../components/auctions/AuctionPanel';
import PhaseBadge from '../../components/exhibitions/PhaseBadge';
import DateTimePicker from '../../components/ui/DateTimePicker';
import Select from '../../components/ui/Select';
import type {
    Exhibition,
    ExhibitionItemView,
    ExhibitionMemberView,
    ExhibitionPhase,
    ExhibitionStats,
    Photo,
    SharedProps,
} from '../../types';
import { formatDateTime, formatMoney, localInputToIso } from '../../lib/utils';

interface CollectionOption {
    id: number;
    name: string;
    photo_ids: number[];
}

interface Props {
    exhibition: Exhibition;
    phase: ExhibitionPhase;
    stats: ExhibitionStats | null;
    items: ExhibitionItemView[];
    members: ExhibitionMemberView[];
    my_photos: Photo[];
    my_collections: CollectionOption[];
    owned_ids: number[];
    is_host: boolean;
    can_manage: boolean;
    viewer: number | null;
}

export default function ExhibitionShow({
    exhibition,
    phase,
    stats,
    items,
    members,
    my_photos,
    my_collections,
    owned_ids,
    is_host,
    can_manage,
    viewer,
}: Props) {
    const page = usePage();
    const shared = page.props as unknown as SharedProps;
    const money = shared.money;
    const [editing, setEditing] = useState(false);
    const [adding, setAdding] = useState(false);
    const [collectionFilter, setCollectionFilter] = useState('');
    const publish = useForm({});
    const edit = useForm({
        title: exhibition.title,
        description: exhibition.description ?? '',
        visibility: exhibition.visibility,
        starts_at: toLocalInput(exhibition.starts_at),
        ends_at: toLocalInput(exhibition.ends_at),
    });
    const add = useForm({ photo_id: my_photos[0]?.id ? String(my_photos[0].id) : '', note: '' });
    const invite = useForm({ identifier: '' });

    const availablePhotos = useMemo(() => {
        const collection = my_collections.find((entry) => String(entry.id) === collectionFilter);

        return collection ? my_photos.filter((photo) => collection.photo_ids.includes(photo.id)) : my_photos;
    }, [collectionFilter, my_collections, my_photos]);

    const host = members.find((member) => member.is_host);
    const cover = items[0]?.photo;

    function publishRoom() {
        publish.post(`/exhibitions/${exhibition.slug}/publish`, { preserveScroll: true });
    }

    function submitEdit(event: React.FormEvent) {
        event.preventDefault();
        edit.transform((data) => ({
            ...data,
            starts_at: localInputToIso(data.starts_at),
            ends_at: localInputToIso(data.ends_at),
        }));
        edit.patch(`/exhibitions/${exhibition.slug}`, {
            preserveScroll: true,
            onSuccess: () => setEditing(false),
        });
    }

    function submitItem(event: React.FormEvent) {
        event.preventDefault();
        add.post(`/exhibitions/${exhibition.slug}/items`, {
            preserveScroll: true,
            onSuccess: () => {
                add.reset('note');
                setAdding(false);
            },
        });
    }

    function submitInvite(event: React.FormEvent) {
        event.preventDefault();
        invite.post(`/exhibitions/${exhibition.slug}/members`, {
            preserveScroll: true,
            onSuccess: () => invite.reset(),
        });
    }

    function removeItem(item: ExhibitionItemView) {
        if (!window.confirm('Remove this work from the exhibition?')) return;
        router.delete(`/exhibitions/${exhibition.slug}/items/${item.id}`, { preserveScroll: true });
    }

    function removeMember(member: ExhibitionMemberView) {
        if (!window.confirm(`Remove ${member.name} from this room?`)) return;
        router.delete(`/exhibitions/${exhibition.slug}/members/${member.id}`, { preserveScroll: true });
    }

    return (
        <Layout wide>
            <section className="relative mx-auto w-full max-w-[1600px] px-4 pb-10 pt-8 sm:px-6 lg:px-8">
                <div className="relative overflow-hidden rounded-[2rem] border border-line bg-panel">
                    {cover ? (
                        <img
                            src={`/images/${cover.storage_path}/large.jpg`}
                            alt=""
                            className="h-[320px] w-full object-cover sm:h-[420px]"
                        />
                    ) : (
                        <div className="flex h-[280px] items-center justify-center bg-gradient-to-br from-panel to-canvas">
                            <Sparkles className="size-10 text-muted/30" />
                        </div>
                    )}
                    <div className="absolute inset-0 bg-gradient-to-t from-black/75 via-black/20 to-transparent" />
                    <div className="absolute inset-x-0 bottom-0 p-5 text-white sm:p-8">
                        <div className="flex flex-wrap items-center gap-2 text-[10px] font-semibold uppercase tracking-[0.18em] text-white/70">
                            <PhaseBadge phase={phase} startsAt={exhibition.starts_at} endsAt={exhibition.ends_at} />
                            <span className="flex items-center gap-1">
                                {exhibition.visibility === 'public' ? (
                                    <Globe2 className="size-3" />
                                ) : (
                                    <Lock className="size-3" />
                                )}
                                {exhibition.visibility}
                            </span>
                            {exhibition.starts_at && (
                                <span className="flex items-center gap-1">
                                    <CalendarDays className="size-3" />
                                    {formatDateTime(exhibition.starts_at)}
                                    {exhibition.ends_at ? ` → ${formatDateTime(exhibition.ends_at)}` : ''}
                                </span>
                            )}
                        </div>
                        <h1 className="mt-3 max-w-3xl font-display text-4xl leading-[1.02] tracking-tight sm:text-6xl">
                            {exhibition.title}
                        </h1>
                        <p className="mt-3 max-w-2xl text-sm leading-relaxed text-white/75">
                            {exhibition.description ?? `A shared room hosted by ${host?.name ?? 'a member'}.`}
                        </p>
                        <div className="mt-4 flex flex-wrap items-center gap-2">
                            <span className="rounded-full bg-white/15 px-3 py-1.5 text-xs font-medium backdrop-blur">
                                Hosted by {host?.name ?? 'a member'}
                            </span>
                            <span className="rounded-full bg-white/15 px-3 py-1.5 text-xs font-medium backdrop-blur">
                                {members.filter((member) => member.status === 'active').length} exhibitors
                            </span>
                            <span className="rounded-full bg-white/15 px-3 py-1.5 text-xs font-medium backdrop-blur">
                                {items.length} works
                            </span>
                        </div>
                    </div>
                </div>

                <div className="mt-4 flex flex-wrap items-center gap-2">
                    {is_host && exhibition.status !== 'live' && (
                        <button
                            type="button"
                            onClick={publishRoom}
                            disabled={publish.processing}
                            className="inline-flex h-9 items-center gap-1.5 rounded-full bg-ink px-4 text-xs font-semibold text-canvas transition hover:bg-accent hover:text-accent-ink disabled:opacity-50"
                        >
                            {publish.processing ? (
                                <Loader2 className="size-3.5 animate-spin" />
                            ) : (
                                <Sparkles className="size-3.5" />
                            )}
                            Publish exhibition
                        </button>
                    )}
                    {can_manage && (
                        <button
                            type="button"
                            onClick={() => setAdding((open) => !open)}
                            className="inline-flex h-9 items-center gap-1.5 rounded-full border border-line bg-surface px-4 text-xs font-semibold transition hover:border-ink/30"
                        >
                            <Plus className="size-3.5" />
                            Add work
                        </button>
                    )}
                    {is_host && (
                        <button
                            type="button"
                            onClick={() => setEditing((open) => !open)}
                            className="inline-flex h-9 items-center gap-1.5 rounded-full border border-line bg-surface px-4 text-xs font-semibold transition hover:border-ink/30"
                        >
                            Edit room
                        </button>
                    )}
                    {is_host && exhibition.status === 'draft' && (
                        <span className="rounded-full bg-panel px-3 py-1.5 text-[11px] text-muted">
                            Draft preview — only members can see this room.
                        </span>
                    )}
                </div>

                {can_manage && stats && (
                    <div className="mt-4 rounded-2xl border border-line bg-surface p-4">
                        <div className="flex flex-wrap items-center justify-between gap-2">
                            <div className="flex items-center gap-1.5 text-[10px] font-semibold uppercase tracking-[0.18em] text-muted">
                                <TrendingUp className="size-3.5 text-accent" />
                                Room pulse
                            </div>
                            <span className="text-[10px] text-muted">Only the host and exhibitors see this</span>
                        </div>
                        <div className="mt-3 grid grid-cols-2 gap-2 sm:grid-cols-4">
                            <PulseStat
                                icon={Eye}
                                label="Visitors"
                                value={stats.visitors}
                                hint={`${stats.views} room view${stats.views === 1 ? '' : 's'}`}
                            />
                            <PulseStat
                                icon={Gavel}
                                label="Bids"
                                value={stats.bids}
                                hint={`${stats.bidders} bidder${stats.bidders === 1 ? '' : 's'}`}
                            />
                            <PulseStat
                                icon={TrendingUp}
                                label="Bid value"
                                value={formatMoney(stats.current_bid_total_cents, money.currency)}
                                hint={`${stats.active_auctions} live auction${stats.active_auctions === 1 ? '' : 's'} now`}
                            />
                            <PulseStat
                                icon={Users}
                                label="Works with bids"
                                value={`${stats.works_with_bids}/${items.length}`}
                                hint="photographs drawing bids"
                            />
                        </div>
                        {stats.top_bid ? (
                            <Link
                                href={`/auctions/${stats.top_bid.auction_id}`}
                                className="mt-3 flex flex-wrap items-center gap-2 rounded-xl border border-accent/30 bg-accent/5 px-3 py-2 text-xs transition hover:border-accent"
                            >
                                <Trophy className="size-3.5 text-accent" />
                                <span className="font-semibold">Top bid:</span>
                                <span className="min-w-0 flex-1 truncate">{stats.top_bid.title}</span>
                                <span className="font-display text-lg tabular-nums">
                                    {formatMoney(stats.top_bid.amount_cents, stats.top_bid.currency)}
                                </span>
                                <span className="text-[10px] text-muted">{stats.top_bid.bid_count} bids</span>
                            </Link>
                        ) : (
                            <p className="mt-3 rounded-xl border border-dashed border-line px-3 py-2 text-[11px] text-muted">
                                No bids yet. Start an auction on a work you own and collectors will see it here.
                            </p>
                        )}
                    </div>
                )}

                {editing && is_host && (
                    <form
                        onSubmit={submitEdit}
                        className="animate-fade-up mt-4 rounded-2xl border border-line bg-surface p-4"
                    >
                        <div className="grid gap-3 sm:grid-cols-2">
                            <input
                                value={edit.data.title}
                                onChange={(event) => edit.setData('title', event.target.value)}
                                className="h-10 rounded-xl border border-line bg-canvas px-3 text-sm outline-none focus:border-accent sm:col-span-2"
                                placeholder="Title"
                            />
                            <textarea
                                value={edit.data.description}
                                onChange={(event) => edit.setData('description', event.target.value)}
                                rows={3}
                                className="resize-y rounded-xl border border-line bg-canvas px-3 py-2.5 text-sm outline-none focus:border-accent sm:col-span-2"
                                placeholder="Description"
                            />
                            <Select
                                value={edit.data.visibility}
                                onChange={(value) => edit.setData('visibility', value as 'public' | 'private')}
                                options={[
                                    { value: 'public', label: 'Public' },
                                    { value: 'private', label: 'Private' },
                                ]}
                                ariaLabel="Visibility"
                                className="h-10 rounded-xl border border-line bg-canvas px-3 text-sm outline-none focus-visible:border-accent"
                            />
                            <div className="grid grid-cols-2 gap-2">
                                <DateTimePicker
                                    value={edit.data.starts_at}
                                    onChange={(value) => edit.setData('starts_at', value)}
                                    placeholder="Opens"
                                    ariaLabel="Opens"
                                    className="h-10 rounded-xl border border-line bg-canvas px-2 text-xs outline-none focus-visible:border-accent"
                                />
                                <DateTimePicker
                                    value={edit.data.ends_at}
                                    onChange={(value) => edit.setData('ends_at', value)}
                                    placeholder="Closes"
                                    ariaLabel="Closes"
                                    className="h-10 rounded-xl border border-line bg-canvas px-2 text-xs outline-none focus-visible:border-accent"
                                />
                            </div>
                        </div>
                        {Object.values(edit.errors).length > 0 && (
                            <p className="mt-2 text-xs text-red-500">{Object.values(edit.errors)[0]}</p>
                        )}
                        <button
                            type="submit"
                            disabled={edit.processing}
                            className="mt-3 inline-flex h-9 items-center gap-2 rounded-xl bg-accent px-4 text-xs font-semibold text-accent-ink disabled:opacity-50"
                        >
                            {edit.processing ? <Loader2 className="size-3.5 animate-spin" /> : null}
                            Save room
                        </button>
                    </form>
                )}

                {adding && can_manage && (
                    <form
                        onSubmit={submitItem}
                        className="animate-fade-up mt-4 rounded-2xl border border-line bg-surface p-4"
                    >
                        {my_photos.length === 0 ? (
                            <p className="text-sm text-muted">
                                You have no unexhibited photographs.{' '}
                                <Link href="/studio/photos" className="font-semibold text-accent">
                                    Upload one
                                </Link>{' '}
                                or win one at auction.
                            </p>
                        ) : (
                            <>
                                {my_collections.length > 0 && (
                                    <div className="mb-3 flex flex-wrap items-center gap-2">
                                        <span className="text-[11px] font-semibold text-muted">From collection</span>
                                        <Select
                                            value={collectionFilter}
                                            onChange={(value) => {
                                                setCollectionFilter(value);
                                                const collection = my_collections.find(
                                                    (entry) => String(entry.id) === value,
                                                );
                                                const first = collection
                                                    ? my_photos.find((photo) => collection.photo_ids.includes(photo.id))
                                                    : my_photos[0];

                                                add.setData('photo_id', first ? String(first.id) : '');
                                            }}
                                            options={[
                                                { value: '', label: 'All owned photographs' },
                                                ...my_collections.map((collection) => ({
                                                    value: String(collection.id),
                                                    label: collection.name,
                                                })),
                                            ]}
                                            placeholder="All owned photographs"
                                            ariaLabel="Filter by collection"
                                            className="h-8 max-w-[18rem] rounded-full border border-line bg-canvas px-3 text-xs outline-none focus-visible:border-accent"
                                        />
                                    </div>
                                )}
                                {availablePhotos.length === 0 ? (
                                    <p className="rounded-xl border border-dashed border-line px-4 py-3 text-xs text-muted">
                                        This collection has no works you own. Choose another collection or upload a
                                        photograph first.
                                    </p>
                                ) : (
                                    <div className="grid gap-3 sm:grid-cols-[1fr_1.4fr_auto]">
                                        <Select
                                            value={add.data.photo_id}
                                            onChange={(value) => add.setData('photo_id', value)}
                                            options={availablePhotos.map((photo) => ({
                                                value: String(photo.id),
                                                label: photo.title,
                                            }))}
                                            placeholder="Choose a photograph"
                                            ariaLabel="Photograph"
                                            className="h-10 rounded-xl border border-line bg-canvas px-3 text-sm outline-none focus-visible:border-accent"
                                        />
                                        <input
                                            value={add.data.note}
                                            onChange={(event) => add.setData('note', event.target.value)}
                                            placeholder="Optional wall note"
                                            className="h-10 rounded-xl border border-line bg-canvas px-3 text-sm outline-none focus:border-accent"
                                        />
                                        <button
                                            type="submit"
                                            disabled={add.processing}
                                            className="inline-flex h-10 items-center gap-2 rounded-xl bg-ink px-4 text-xs font-semibold text-canvas disabled:opacity-50"
                                        >
                                            {add.processing ? (
                                                <Loader2 className="size-3.5 animate-spin" />
                                            ) : (
                                                <Plus className="size-3.5" />
                                            )}
                                            Hang it
                                        </button>
                                    </div>
                                )}
                                {Object.values(add.errors).length > 0 && (
                                    <p className="mt-2 text-xs text-red-500">{Object.values(add.errors)[0]}</p>
                                )}
                            </>
                        )}
                    </form>
                )}
            </section>

            <section className="mx-auto w-full max-w-[1600px] px-4 pb-12 sm:px-6 lg:px-8">
                {items.length === 0 ? (
                    <div className="rounded-3xl border border-dashed border-line bg-surface px-6 py-20 text-center">
                        <Sparkles className="mx-auto size-8 text-muted/30" />
                        <h2 className="mt-4 font-display text-3xl">The walls are empty</h2>
                        <p className="mx-auto mt-2 max-w-md text-sm text-muted">
                            Add photographs you own, or invite a co-exhibitor to bring their own.
                        </p>
                    </div>
                ) : (
                    <div className="columns-1 gap-4 sm:columns-2 lg:columns-3">
                        {items.map((item) => (
                            <article
                                key={item.id}
                                className="mb-4 break-inside-avoid overflow-hidden rounded-2xl border border-line bg-surface"
                            >
                                <Link href={`/photos/${item.photo.slug}`} className="group block bg-panel">
                                    <img
                                        src={`/images/${item.photo.storage_path}/medium.jpg`}
                                        alt={item.photo.title}
                                        className="w-full object-cover transition duration-700 group-hover:scale-[1.02]"
                                    />
                                </Link>
                                <div className="p-4">
                                    <div className="flex items-start justify-between gap-2">
                                        <div className="min-w-0">
                                            <Link
                                                href={`/photos/${item.photo.slug}`}
                                                className="font-display text-xl hover:text-accent"
                                            >
                                                {item.photo.title}
                                            </Link>
                                            <p className="mt-1 text-[11px] text-muted">by {item.photo.author}</p>
                                        </div>
                                        {item.can_remove && (
                                            <button
                                                type="button"
                                                onClick={() => removeItem(item)}
                                                aria-label="Remove from exhibition"
                                                className="flex size-7 shrink-0 items-center justify-center rounded-full border border-line text-muted transition hover:border-red-300 hover:text-red-500"
                                            >
                                                <Trash2 className="size-3.5" />
                                            </button>
                                        )}
                                    </div>
                                    {item.note && (
                                        <p className="mt-2 text-xs leading-relaxed text-muted">{item.note}</p>
                                    )}
                                    <p className="mt-2 text-[10px] uppercase tracking-[0.14em] text-muted">
                                        Contributed by {item.added_by_name}
                                    </p>

                                    <div className="mt-3">
                                        {item.auction ? (
                                            <AuctionPanel
                                                auction={item.auction}
                                                money={money}
                                                viewer={viewer}
                                                compact
                                            />
                                        ) : viewer && owned_ids.includes(item.photo_id) ? (
                                            <Link
                                                href={`/auctions/create?photo_id=${item.photo_id}&exhibition_id=${exhibition.id}`}
                                                className="inline-flex h-8 items-center gap-1.5 rounded-full border border-line px-3 text-[11px] font-semibold text-muted transition hover:border-ink/30 hover:text-ink"
                                            >
                                                <Gavel className="size-3" />
                                                Auction this work
                                            </Link>
                                        ) : (
                                            <span className="text-[10px] text-muted">{item.photo.license}</span>
                                        )}
                                    </div>
                                </div>
                            </article>
                        ))}
                    </div>
                )}
            </section>

            <section className="mx-auto w-full max-w-[1600px] px-4 pb-20 sm:px-6 lg:px-8">
                <div className="grid gap-8 lg:grid-cols-[1.2fr_1fr]">
                    <div>
                        <div className="flex items-center gap-2">
                            <Users className="size-4 text-accent" />
                            <h2 className="font-display text-3xl tracking-tight">Exhibitors</h2>
                        </div>
                        <div className="mt-4 divide-y divide-line rounded-2xl border border-line bg-surface">
                            {members.map((member) => (
                                <div key={member.id} className="flex items-center justify-between gap-3 px-4 py-3">
                                    <div className="min-w-0">
                                        <p className="truncate text-sm font-medium">{member.name}</p>
                                        <p className="text-[11px] text-muted">
                                            {member.role} · {member.status}
                                            {member.invited_identifier && member.status === 'invited'
                                                ? ` · ${member.invited_identifier}`
                                                : ''}
                                        </p>
                                    </div>
                                    {is_host && !member.is_host && (
                                        <button
                                            type="button"
                                            onClick={() => removeMember(member)}
                                            className="text-[11px] font-semibold text-muted transition hover:text-red-500"
                                        >
                                            Remove
                                        </button>
                                    )}
                                </div>
                            ))}
                        </div>
                    </div>

                    {is_host && (
                        <div>
                            <h2 className="font-display text-3xl tracking-tight">Invite a co-exhibitor</h2>
                            <p className="mt-2 text-sm leading-relaxed text-muted">
                                Send an invitation by email or phone. They sign in with a one-time code and add
                                photographs they own to this room.
                            </p>
                            <form onSubmit={submitInvite} className="mt-4 flex gap-2">
                                <input
                                    value={invite.data.identifier}
                                    onChange={(event) => invite.setData('identifier', event.target.value)}
                                    placeholder="photographer@example.com"
                                    className="h-10 min-w-0 flex-1 rounded-xl border border-line bg-canvas px-3.5 text-sm outline-none focus:border-accent"
                                />
                                <button
                                    type="submit"
                                    disabled={invite.processing}
                                    className="inline-flex h-10 items-center gap-1.5 rounded-xl bg-ink px-4 text-xs font-semibold text-canvas disabled:opacity-50"
                                >
                                    {invite.processing ? (
                                        <Loader2 className="size-3.5 animate-spin" />
                                    ) : (
                                        <Send className="size-3.5" />
                                    )}
                                    Invite
                                </button>
                            </form>
                            {invite.errors.identifier && (
                                <p className="mt-2 text-xs text-red-500">{invite.errors.identifier}</p>
                            )}
                        </div>
                    )}
                </div>
            </section>
        </Layout>
    );
}

function PulseStat({
    icon: Icon,
    label,
    value,
    hint,
}: {
    icon: React.ComponentType<{ className?: string }>;
    label: string;
    value: string | number;
    hint: string;
}) {
    return (
        <div className="rounded-xl border border-line bg-canvas px-3 py-2.5">
            <p className="flex items-center gap-1 text-[9px] font-semibold uppercase tracking-[0.16em] text-muted">
                <Icon className="size-3" />
                {label}
            </p>
            <p className="mt-1 font-display text-2xl leading-tight tabular-nums">{value}</p>
            <p className="text-[10px] text-muted">{hint}</p>
        </div>
    );
}

function toLocalInput(value: string | null): string {
    if (!value) return '';
    const date = new Date(value);
    const pad = (part: number) => String(part).padStart(2, '0');

    return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}T${pad(date.getHours())}:${pad(date.getMinutes())}`;
}
