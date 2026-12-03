import { Link, useForm } from '@inertiajs/react';
import { ArrowRight, KeyRound, Loader2, Mail, ShieldCheck, Smartphone } from 'lucide-react';

import Layout from '../../components/Layout';

export default function Login() {
    const form = useForm({ identifier: '', accepted_terms: false });

    function submit(event: React.FormEvent) {
        event.preventDefault();
        form.post('/login');
    }

    return (
        <Layout>
            <div className="mx-auto grid w-full max-w-5xl gap-10 px-4 py-16 sm:px-6 lg:grid-cols-[1.05fr_0.95fr] lg:items-center lg:py-24">
                <div>
                    <div className="inline-flex items-center gap-2 rounded-full border border-line bg-surface px-3 py-1.5 text-[10px] font-semibold uppercase tracking-[0.18em] text-muted">
                        <KeyRound className="size-3.5 text-accent" />
                        Passwordless access
                    </div>
                    <h1 className="mt-5 font-display text-5xl leading-[1.02] tracking-tight sm:text-6xl">
                        One code.
                        <br />
                        Your whole studio.
                    </h1>
                    <p className="mt-5 max-w-md text-sm leading-relaxed text-muted">
                        No passwords, no signup forms. Enter your email or phone number and we&apos;ll send a six-digit
                        code. Your collections, uploads, exhibitions, and auction wins stay tied to that verified
                        contact.
                    </p>

                    <div className="mt-8 grid gap-3 sm:grid-cols-2">
                        <Feature icon={Mail} title="Email" text="A code sent to your inbox, valid for ten minutes." />
                        <Feature
                            icon={Smartphone}
                            title="Phone"
                            text="E.164 numbers, including Bangladeshi local formats."
                        />
                    </div>
                </div>

                <div className="rounded-3xl border border-line bg-surface p-6 shadow-[0_24px_80px_-40px_rgba(0,0,0,0.45)] sm:p-8">
                    <div className="flex items-center gap-2 text-[10px] font-semibold uppercase tracking-[0.18em] text-muted">
                        <ShieldCheck className="size-4 text-accent" />
                        Secure sign in
                    </div>
                    <h2 className="mt-3 font-display text-3xl tracking-tight">Welcome back</h2>
                    <p className="mt-2 text-sm text-muted">
                        New here? The same form creates your account the first time you verify a code.
                    </p>

                    <form onSubmit={submit} className="mt-7 space-y-4">
                        <div>
                            <label htmlFor="identifier" className="text-xs font-semibold text-muted">
                                Email or phone number
                            </label>
                            <input
                                id="identifier"
                                type="text"
                                inputMode="email"
                                autoComplete="email"
                                autoFocus
                                value={form.data.identifier}
                                onChange={(event) => form.setData('identifier', event.target.value)}
                                placeholder="you@example.com or +8801712345678"
                                className="mt-1.5 h-11 w-full rounded-xl border border-line bg-canvas px-3.5 text-sm outline-none transition focus:border-accent"
                            />
                            {form.errors.identifier && (
                                <p className="mt-1.5 text-xs text-red-500">{form.errors.identifier}</p>
                            )}
                        </div>

                        <label className="flex items-start gap-2.5 rounded-xl border border-line bg-canvas/60 p-3">
                            <input
                                type="checkbox"
                                checked={form.data.accepted_terms}
                                onChange={(event) => form.setData('accepted_terms', event.target.checked)}
                                aria-required="true"
                                className="mt-0.5 size-4 shrink-0 accent-[var(--accent)]"
                            />
                            <span className="text-[11px] leading-relaxed text-muted">
                                I am 18 or older and I agree to the{' '}
                                <Link
                                    href="/terms"
                                    className="font-medium text-ink underline decoration-line underline-offset-4"
                                >
                                    Terms of Service
                                </Link>
                                ,{' '}
                                <Link
                                    href="/privacy"
                                    className="font-medium text-ink underline decoration-line underline-offset-4"
                                >
                                    Privacy Policy
                                </Link>
                                , and{' '}
                                <Link
                                    href="/acceptable-use"
                                    className="font-medium text-ink underline decoration-line underline-offset-4"
                                >
                                    Acceptable Use Policy
                                </Link>
                                .
                            </span>
                        </label>
                        {form.errors.accepted_terms && (
                            <p className="text-xs text-red-500">{form.errors.accepted_terms}</p>
                        )}

                        <button
                            type="submit"
                            disabled={form.processing || !form.data.accepted_terms}
                            className="inline-flex h-11 w-full items-center justify-center gap-2 rounded-xl bg-ink px-5 text-sm font-semibold text-canvas transition hover:bg-accent hover:text-accent-ink disabled:opacity-50"
                        >
                            {form.processing ? <Loader2 className="size-4 animate-spin" /> : null}
                            Send my code
                            <ArrowRight className="size-4" />
                        </button>
                    </form>

                    <p className="mt-6 text-center text-[11px] leading-relaxed text-muted">
                        Original authorship never changes hands. Ownership can transfer; copyright does not.
                    </p>

                    <div className="mt-6 border-t border-line pt-4 text-center text-[11px] text-muted">
                        Gallery staff?{' '}
                        <Link
                            href="/admin/login"
                            className="font-semibold text-ink underline decoration-line underline-offset-4"
                        >
                            Admin sign in
                        </Link>
                    </div>
                </div>
            </div>
        </Layout>
    );
}

function Feature({ icon: Icon, title, text }: { icon: typeof Mail; title: string; text: string }) {
    return (
        <div className="rounded-2xl border border-line bg-surface p-4">
            <Icon className="size-4 text-accent" />
            <p className="mt-3 text-sm font-semibold">{title}</p>
            <p className="mt-1 text-xs leading-relaxed text-muted">{text}</p>
        </div>
    );
}
