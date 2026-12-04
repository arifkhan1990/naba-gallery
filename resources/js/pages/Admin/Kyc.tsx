import { useForm } from '@inertiajs/react';
import { CheckCircle2, Loader2, ShieldCheck } from 'lucide-react';

import AdminLayout from '../../components/admin/AdminLayout';
import type { KycProfile } from '../../types';
import { formatDateTime } from '../../lib/utils';

interface Props {
    pending: KycProfile[];
    recent: KycProfile[];
}

export default function AdminKyc({ pending, recent }: Props) {
    return (
        <AdminLayout title="Identity reviews" subtitle="Seller verification before payouts">
            <div className="grid gap-6 xl:grid-cols-[1.05fr_0.95fr]">
                <section>
                    <div className="flex items-center gap-2">
                        <ShieldCheck className="size-4 text-white/50" />
                        <h2 className="text-sm font-semibold">Waiting for review</h2>
                        <span className="ml-auto rounded-full bg-amber-400/10 px-2 py-0.5 text-[10px] font-semibold text-amber-300">
                            {pending.length}
                        </span>
                    </div>
                    <div className="mt-4 space-y-3">
                        {pending.map((profile) => (
                            <ReviewCard key={profile.id} profile={profile} />
                        ))}
                        {pending.length === 0 && (
                            <p className="rounded-2xl border border-dashed border-white/10 px-4 py-12 text-center text-xs text-white/35">
                                No identity submissions waiting.
                            </p>
                        )}
                    </div>
                </section>

                <section>
                    <div className="flex items-center gap-2">
                        <CheckCircle2 className="size-4 text-white/50" />
                        <h2 className="text-sm font-semibold">Recently reviewed</h2>
                    </div>
                    <div className="mt-4 space-y-2">
                        {recent.map((profile) => (
                            <div
                                key={profile.id}
                                className="rounded-2xl border border-white/10 bg-white/[0.03] p-4 text-xs"
                            >
                                <div className="flex items-center justify-between gap-2">
                                    <span className="font-semibold">{profile.legal_name}</span>
                                    <span
                                        className={profile.status === 'verified' ? 'text-emerald-300' : 'text-red-300'}
                                    >
                                        {profile.status}
                                    </span>
                                </div>
                                <p className="mt-1 text-[11px] text-white/40">
                                    {profile.user?.name} · {profile.user?.email}
                                </p>
                                <p className="mt-0.5 text-[10px] text-white/30">
                                    Reviewed {profile.reviewed_at ? formatDateTime(profile.reviewed_at) : '—'}
                                </p>
                                {profile.admin_note && (
                                    <p className="mt-2 rounded-lg bg-black/20 px-2 py-1 text-[10px] text-white/40">
                                        {profile.admin_note}
                                    </p>
                                )}
                            </div>
                        ))}
                        {recent.length === 0 && (
                            <p className="rounded-2xl border border-dashed border-white/10 px-4 py-10 text-center text-xs text-white/30">
                                No reviews yet.
                            </p>
                        )}
                    </div>
                </section>
            </div>
        </AdminLayout>
    );
}

function ReviewCard({ profile }: { profile: KycProfile }) {
    const form = useForm({ status: 'verified', admin_note: '' });

    function submit(event: React.FormEvent) {
        event.preventDefault();
        form.patch(`/admin/kyc/${profile.id}`, { preserveScroll: true });
    }

    return (
        <form onSubmit={submit} className="rounded-2xl border border-white/10 bg-white/[0.03] p-4">
            <div className="flex items-start justify-between gap-3">
                <div>
                    <p className="text-sm font-semibold">{profile.legal_name}</p>
                    <p className="mt-1 text-[11px] text-white/40">
                        {profile.user?.name} · {profile.user?.email}
                    </p>
                    <p className="mt-1 text-[10px] text-white/30">
                        {profile.id_type.toUpperCase()} {profile.id_number} · DOB {profile.date_of_birth}
                    </p>
                    <p className="mt-1 text-[10px] text-white/30">
                        {profile.address_line}, {profile.city}, {profile.country}
                    </p>
                </div>
                <span className="rounded-full bg-amber-400/10 px-2 py-0.5 text-[10px] font-semibold text-amber-300">
                    {profile.status}
                </span>
            </div>

            <div className="mt-3 grid gap-2 sm:grid-cols-[140px_1fr]">
                <select
                    value={form.data.status}
                    onChange={(event) => form.setData('status', event.target.value)}
                    className="admin-field"
                >
                    <option value="verified">Verify</option>
                    <option value="rejected">Reject</option>
                </select>
                <input
                    value={form.data.admin_note}
                    onChange={(event) => form.setData('admin_note', event.target.value)}
                    className="admin-field"
                    placeholder="Review note"
                />
            </div>

            {Object.values(form.errors).length > 0 && (
                <p className="mt-2 text-[11px] font-medium text-red-400">{Object.values(form.errors)[0]}</p>
            )}

            <button
                type="submit"
                disabled={form.processing}
                className="mt-3 inline-flex h-8 items-center gap-1.5 rounded-full bg-white px-3 text-[11px] font-semibold text-black transition hover:bg-[#f2b34b] disabled:opacity-50"
            >
                {form.processing && <Loader2 className="size-3.5 animate-spin" />}
                Save review
            </button>
        </form>
    );
}
