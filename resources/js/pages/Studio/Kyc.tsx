import { Link } from '@inertiajs/react';
import { useForm } from '@inertiajs/react';
import { ArrowLeft, CheckCircle2, Clock3, Loader2, ShieldCheck, XCircle } from 'lucide-react';

import Layout from '../../components/Layout';
import type { KycProfile } from '../../types';
import { formatDateTime } from '../../lib/utils';

interface Props {
    profile: KycProfile | null;
    kyc_required: boolean;
}

export default function StudioKyc({ profile, kyc_required }: Props) {
    const form = useForm({
        legal_name: profile?.legal_name ?? '',
        date_of_birth: profile?.date_of_birth ?? '',
        address_line: profile?.address_line ?? '',
        city: profile?.city ?? '',
        country: profile?.country ?? 'Bangladesh',
        id_type: profile?.id_type ?? 'nid',
        id_number: profile?.id_number ?? '',
    });

    function submit(event: React.FormEvent) {
        event.preventDefault();
        form.post('/studio/kyc');
    }

    const locked = profile?.status === 'pending' || profile?.status === 'verified';

    return (
        <Layout>
            <div className="mx-auto w-full max-w-3xl px-4 py-10 sm:px-6 lg:py-14">
                <Link
                    href="/studio/wallet"
                    className="inline-flex items-center gap-1.5 text-xs text-muted hover:text-ink"
                >
                    <ArrowLeft className="size-3.5" />
                    Wallet
                </Link>
                <div className="mt-5 flex items-center gap-2 text-[10px] font-semibold uppercase tracking-[0.2em] text-muted">
                    <ShieldCheck className="size-3.5 text-accent" />
                    Identity verification
                </div>
                <h1 className="mt-2 font-display text-5xl tracking-tight">Know your seller</h1>
                <p className="mt-2 max-w-2xl text-sm leading-relaxed text-muted">
                    Payouts require an identity record under our AML policy. Your details are reviewed by the studio and
                    are not shown on your public profile.
                    {!kyc_required && ' Verification is optional on this deployment.'}
                </p>

                {profile && (
                    <div className="mt-5 flex items-start gap-3 rounded-2xl border border-line bg-surface p-4">
                        {profile.status === 'verified' ? (
                            <CheckCircle2 className="mt-0.5 size-5 text-emerald-600" />
                        ) : profile.status === 'pending' ? (
                            <Clock3 className="mt-0.5 size-5 text-amber-600" />
                        ) : (
                            <XCircle className="mt-0.5 size-5 text-red-600" />
                        )}
                        <div>
                            <p className="text-sm font-semibold capitalize">{profile.status}</p>
                            <p className="mt-1 text-[11px] text-muted">
                                Submitted {formatDateTime(profile.submitted_at)}
                                {profile.reviewed_at ? ` · reviewed ${formatDateTime(profile.reviewed_at)}` : ''}
                            </p>
                            {profile.admin_note && (
                                <p className="mt-2 rounded-xl bg-panel px-3 py-2 text-[11px] text-muted">
                                    {profile.admin_note}
                                </p>
                            )}
                        </div>
                    </div>
                )}

                {!locked && (
                    <form onSubmit={submit} className="mt-6 rounded-3xl border border-line bg-surface p-5 sm:p-6">
                        <div className="grid gap-4 sm:grid-cols-2">
                            <Field label="Legal name" error={form.errors.legal_name}>
                                <input
                                    value={form.data.legal_name}
                                    onChange={(event) => form.setData('legal_name', event.target.value)}
                                    className="field"
                                    autoComplete="name"
                                />
                            </Field>
                            <Field label="Date of birth (YYYY-MM-DD)" error={form.errors.date_of_birth}>
                                <input
                                    value={form.data.date_of_birth}
                                    onChange={(event) => form.setData('date_of_birth', event.target.value)}
                                    className="field"
                                    placeholder="1990-01-31"
                                />
                            </Field>
                            <div className="sm:col-span-2">
                                <Field label="Address" error={form.errors.address_line}>
                                    <textarea
                                        value={form.data.address_line}
                                        onChange={(event) => form.setData('address_line', event.target.value)}
                                        className="field min-h-20"
                                        autoComplete="street-address"
                                    />
                                </Field>
                            </div>
                            <Field label="City" error={form.errors.city}>
                                <input
                                    value={form.data.city}
                                    onChange={(event) => form.setData('city', event.target.value)}
                                    className="field"
                                />
                            </Field>
                            <Field label="Country" error={form.errors.country}>
                                <input
                                    value={form.data.country}
                                    onChange={(event) => form.setData('country', event.target.value)}
                                    className="field"
                                />
                            </Field>
                            <Field label="Document type" error={form.errors.id_type}>
                                <select
                                    value={form.data.id_type}
                                    onChange={(event) => form.setData('id_type', event.target.value)}
                                    className="field"
                                >
                                    <option value="nid">National ID</option>
                                    <option value="passport">Passport</option>
                                </select>
                            </Field>
                            <Field label="Document number" error={form.errors.id_number}>
                                <input
                                    value={form.data.id_number}
                                    onChange={(event) => form.setData('id_number', event.target.value)}
                                    className="field"
                                />
                            </Field>
                        </div>
                        {Object.values(form.errors).length > 0 && (
                            <p className="mt-3 text-[11px] font-medium text-red-500">{Object.values(form.errors)[0]}</p>
                        )}
                        <button
                            type="submit"
                            disabled={form.processing}
                            className="mt-4 inline-flex h-10 items-center gap-2 rounded-full bg-ink px-5 text-sm font-semibold text-canvas transition hover:bg-accent hover:text-accent-ink disabled:opacity-50"
                        >
                            {form.processing && <Loader2 className="size-4 animate-spin" />}
                            Submit for review
                        </button>
                        <p className="mt-2 text-[10px] text-muted">
                            Submit only accurate information. False details may lead to account suspension.
                        </p>
                    </form>
                )}
            </div>
        </Layout>
    );
}

function Field({ label, error, children }: { label: string; error?: string; children: React.ReactNode }) {
    return (
        <label className="block">
            <span className="text-[11px] font-semibold text-muted">{label}</span>
            <div className="mt-1.5">{children}</div>
            {error && <span className="mt-1 block text-[11px] font-medium text-red-500">{error}</span>}
        </label>
    );
}
