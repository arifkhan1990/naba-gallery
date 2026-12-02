import { Link, router, useForm } from '@inertiajs/react';
import { ArrowLeft, Loader2, ShieldCheck } from 'lucide-react';

import Layout from '../../components/Layout';

interface Props {
    identifier: string;
    channel: 'email' | 'sms';
}

export default function Verify({ identifier, channel }: Props) {
    const form = useForm({ code: '', name: '' });

    function submit(event: React.FormEvent) {
        event.preventDefault();
        form.post('/login/verify');
    }

    function resend() {
        router.post('/login/resend', {}, { preserveScroll: true });
    }

    return (
        <Layout>
            <div className="mx-auto flex w-full max-w-md flex-col justify-center px-4 py-16 sm:px-6 lg:py-24">
                <Link
                    href="/login"
                    className="inline-flex w-fit items-center gap-1.5 text-xs text-muted transition hover:text-ink"
                >
                    <ArrowLeft className="size-3.5" />
                    Use another email or number
                </Link>

                <div className="mt-6 rounded-3xl border border-line bg-surface p-6 sm:p-8">
                    <div className="flex items-center gap-2 text-[10px] font-semibold uppercase tracking-[0.18em] text-muted">
                        <ShieldCheck className="size-4 text-accent" />
                        Code sent by {channel === 'sms' ? 'text message' : 'email'}
                    </div>
                    <h1 className="mt-3 font-display text-4xl tracking-tight">Enter your code</h1>
                    <p className="mt-2 text-sm leading-relaxed text-muted">
                        We sent a six-digit code to <span className="font-semibold text-ink">{identifier}</span>. It
                        expires in ten minutes.
                    </p>

                    <form onSubmit={submit} className="mt-7 space-y-4">
                        <div>
                            <label htmlFor="code" className="text-xs font-semibold text-muted">
                                Six-digit code
                            </label>
                            <input
                                id="code"
                                type="text"
                                inputMode="numeric"
                                autoComplete="one-time-code"
                                autoFocus
                                maxLength={6}
                                value={form.data.code}
                                onChange={(event) =>
                                    form.setData('code', event.target.value.replace(/\D/g, '').slice(0, 6))
                                }
                                placeholder="000000"
                                className="mt-1.5 h-14 w-full rounded-xl border border-line bg-canvas px-4 text-center font-display text-3xl tracking-[0.45em] outline-none transition focus:border-accent"
                            />
                            {form.errors.code && <p className="mt-1.5 text-xs text-red-500">{form.errors.code}</p>}
                        </div>

                        <div>
                            <label htmlFor="name" className="text-xs font-semibold text-muted">
                                Display name <span className="font-normal">(first sign in only)</span>
                            </label>
                            <input
                                id="name"
                                type="text"
                                autoComplete="name"
                                value={form.data.name}
                                onChange={(event) => form.setData('name', event.target.value)}
                                placeholder="How your name appears on exhibitions"
                                className="mt-1.5 h-11 w-full rounded-xl border border-line bg-canvas px-3.5 text-sm outline-none transition focus:border-accent"
                            />
                            {form.errors.name && <p className="mt-1.5 text-xs text-red-500">{form.errors.name}</p>}
                        </div>

                        <button
                            type="submit"
                            disabled={form.processing}
                            className="inline-flex h-11 w-full items-center justify-center gap-2 rounded-xl bg-ink px-5 text-sm font-semibold text-canvas transition hover:bg-accent hover:text-accent-ink disabled:opacity-50"
                        >
                            {form.processing ? <Loader2 className="size-4 animate-spin" /> : null}
                            Verify and continue
                        </button>
                    </form>

                    <button
                        type="button"
                        onClick={resend}
                        className="mt-5 w-full text-center text-xs font-semibold text-accent transition hover:text-ink"
                    >
                        Send a new code
                    </button>
                </div>
            </div>
        </Layout>
    );
}
