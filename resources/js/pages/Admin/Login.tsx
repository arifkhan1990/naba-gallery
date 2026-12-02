import { Link, useForm } from '@inertiajs/react';
import { ArrowLeft, Loader2, LockKeyhole, Mail } from 'lucide-react';

import BrandLogo from '../../components/BrandLogo';

export default function AdminLogin() {
    const form = useForm({ email: '', password: '', remember: false });

    function submit(event: React.FormEvent) {
        event.preventDefault();
        form.post('/admin/login');
    }

    return (
        <div className="grid min-h-screen bg-[#0a0a0b] text-[#f4f0e8] lg:grid-cols-2">
            <div className="flex flex-col px-6 py-8 sm:px-10 lg:px-16">
                <Link
                    href="/"
                    className="inline-flex w-fit items-center gap-2 text-xs text-white/45 transition hover:text-white"
                >
                    <ArrowLeft className="size-3.5" />
                    Back to gallery
                </Link>

                <div className="my-auto w-full max-w-sm py-16">
                    <BrandLogo size="lg" variant="dark" />
                    <h1 className="mt-6 font-display text-4xl tracking-tight">Curator access</h1>
                    <p className="mt-2 text-sm leading-relaxed text-white/45">
                        Sign in to import photographs, manage the archive, and feature a daily pick.
                    </p>

                    <form onSubmit={submit} className="mt-8 space-y-4">
                        <div>
                            <label
                                htmlFor="email"
                                className="text-[10px] font-semibold uppercase tracking-[0.18em] text-white/40"
                            >
                                Email
                            </label>
                            <div className="relative mt-1.5">
                                <Mail className="pointer-events-none absolute left-3 top-1/2 size-4 -translate-y-1/2 text-white/30" />
                                <input
                                    id="email"
                                    type="email"
                                    autoComplete="email"
                                    value={form.data.email}
                                    onChange={(event) => form.setData('email', event.target.value)}
                                    className="h-11 w-full rounded-xl border border-white/10 bg-white/5 pl-10 pr-3 text-sm text-white outline-none transition placeholder:text-white/25 focus:border-white/30"
                                    placeholder="you@example.com"
                                />
                            </div>
                            {form.errors.email && <p className="mt-1.5 text-xs text-red-400">{form.errors.email}</p>}
                        </div>

                        <div>
                            <label
                                htmlFor="password"
                                className="text-[10px] font-semibold uppercase tracking-[0.18em] text-white/40"
                            >
                                Password
                            </label>
                            <div className="relative mt-1.5">
                                <LockKeyhole className="pointer-events-none absolute left-3 top-1/2 size-4 -translate-y-1/2 text-white/30" />
                                <input
                                    id="password"
                                    type="password"
                                    autoComplete="current-password"
                                    value={form.data.password}
                                    onChange={(event) => form.setData('password', event.target.value)}
                                    className="h-11 w-full rounded-xl border border-white/10 bg-white/5 pl-10 pr-3 text-sm text-white outline-none transition placeholder:text-white/25 focus:border-white/30"
                                    placeholder="••••••••"
                                />
                            </div>
                            {form.errors.password && (
                                <p className="mt-1.5 text-xs text-red-400">{form.errors.password}</p>
                            )}
                        </div>

                        <label className="flex items-center gap-2 text-xs text-white/45">
                            <input
                                type="checkbox"
                                checked={form.data.remember}
                                onChange={(event) => form.setData('remember', event.target.checked)}
                                className="size-3.5 rounded border-white/20 bg-transparent accent-white"
                            />
                            Keep me signed in
                        </label>

                        <button
                            type="submit"
                            disabled={form.processing}
                            className="flex h-11 w-full items-center justify-center gap-2 rounded-xl bg-white text-sm font-semibold text-black transition hover:bg-white/90 disabled:opacity-50"
                        >
                            {form.processing && <Loader2 className="size-4 animate-spin" />}
                            Sign in
                        </button>
                    </form>

                    <p className="mt-6 text-[11px] leading-relaxed text-white/30">
                        Admin credentials are configured through the `ADMIN_EMAIL` and `ADMIN_PASSWORD` environment
                        variables and the database seeder.
                    </p>
                </div>
            </div>

            <div className="relative hidden overflow-hidden border-l border-white/10 lg:block">
                <div className="absolute inset-0 bg-[radial-gradient(circle_at_30%_15%,#ff6b3d,transparent_45%),radial-gradient(circle_at_80%_80%,#37546b,transparent_50%)] opacity-45" />
                <div className="absolute inset-0 bg-[linear-gradient(to_top,#0a0a0b,transparent_55%)]" />
                <div className="relative flex h-full flex-col justify-end p-14">
                    <blockquote className="max-w-md font-display text-4xl leading-tight text-white/90">
                        “Photography takes an instant out of time, altering life by holding it still.”
                    </blockquote>
                    <p className="mt-4 text-xs uppercase tracking-[0.22em] text-white/40">Dorothea Lange</p>
                </div>
            </div>
        </div>
    );
}
