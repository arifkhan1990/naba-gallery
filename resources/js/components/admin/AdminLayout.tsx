import { useEffect, useState, type ReactNode } from 'react';
import { Link, router, usePage } from '@inertiajs/react';
import {
    ArrowUpRight,
    Images,
    Landmark,
    LayoutDashboard,
    LogOut,
    Menu,
    Package,
    RotateCcw,
    ShieldCheck,
    Shirt,
    Store,
    UploadCloud,
    X,
} from 'lucide-react';

import type { SharedProps } from '../../types';
import { cn, initials } from '../../lib/utils';
import BrandLogo from '../BrandLogo';
import Toast from '../Toast';

interface Props {
    children: ReactNode;
    title: string;
    subtitle?: string;
    actions?: ReactNode;
}

const navigation = [
    { href: '/admin', label: 'Overview', icon: LayoutDashboard, exact: true },
    { href: '/admin/photos', label: 'Photos', icon: Images, exact: false },
    { href: '/admin/imports', label: 'Imports', icon: UploadCloud, exact: false },
    { href: '/admin/payouts', label: 'Payouts', icon: Landmark, exact: false },
    { href: '/admin/merch/products', label: 'Merch products', icon: Shirt, exact: false },
    { href: '/admin/merch/orders', label: 'Merch orders', icon: Package, exact: false },
    { href: '/admin/merch/returns', label: 'Returns', icon: RotateCcw, exact: false },
    { href: '/admin/kyc', label: 'Identity reviews', icon: ShieldCheck, exact: false },
    { href: '/admin/merch/vendors', label: 'Print partners', icon: Store, exact: false },
];

export default function AdminLayout({ children, title, subtitle, actions }: Props) {
    const page = usePage();
    const props = page.props as unknown as SharedProps;
    const user = props.auth?.user;
    const [open, setOpen] = useState(false);

    useEffect(() => {
        setOpen(false);
    }, [page.url]);

    function logout() {
        router.post('/admin/logout');
    }

    return (
        <div className="min-h-screen bg-[#0a0a0b] text-[#f4f0e8]">
            <aside
                className={cn(
                    'fixed inset-y-0 left-0 z-50 flex w-64 flex-col border-r border-white/10 bg-[#0d0d0f] transition-transform lg:translate-x-0',
                    open ? 'translate-x-0' : '-translate-x-full',
                )}
            >
                <div className="flex h-16 items-center justify-between border-b border-white/10 px-5">
                    <Link href="/admin" className="flex items-center transition hover:opacity-75">
                        <BrandLogo size="md" variant="dark" />
                    </Link>
                    <button
                        type="button"
                        onClick={() => setOpen(false)}
                        className="text-white/50 lg:hidden"
                        aria-label="Close menu"
                    >
                        <X className="size-4" />
                    </button>
                </div>

                <nav className="flex-1 space-y-1 p-3">
                    {navigation.map((item) => {
                        const active = item.exact ? page.url === item.href : page.url.startsWith(item.href);
                        const Icon = item.icon;

                        return (
                            <Link
                                key={item.href}
                                href={item.href}
                                className={cn(
                                    'flex items-center gap-3 rounded-xl px-3 py-2.5 text-sm font-medium transition',
                                    active
                                        ? 'bg-white/10 text-white'
                                        : 'text-white/45 hover:bg-white/5 hover:text-white/80',
                                )}
                            >
                                <Icon className="size-4" />
                                {item.label}
                            </Link>
                        );
                    })}

                    <div className="my-3 h-px bg-white/10" />

                    <Link
                        href="/"
                        className="flex items-center gap-3 rounded-xl px-3 py-2.5 text-sm font-medium text-white/45 transition hover:bg-white/5 hover:text-white/80"
                    >
                        <ArrowUpRight className="size-4" />
                        View gallery
                    </Link>
                </nav>

                <div className="border-t border-white/10 p-3">
                    <div className="flex items-center gap-3 rounded-xl px-2 py-2">
                        <span className="flex size-9 items-center justify-center rounded-full bg-white/10 text-xs font-semibold">
                            {user ? initials(user.name) : 'A'}
                        </span>
                        <div className="min-w-0 flex-1">
                            <p className="truncate text-sm font-medium">{user?.name ?? 'Admin'}</p>
                            <p className="truncate text-[11px] text-white/40">{user?.email}</p>
                        </div>
                        <button
                            type="button"
                            onClick={logout}
                            className="text-white/40 transition hover:text-white"
                            aria-label="Sign out"
                        >
                            <LogOut className="size-4" />
                        </button>
                    </div>
                </div>
            </aside>

            {open && (
                <div
                    className="fixed inset-0 z-40 bg-black/60 backdrop-blur-sm lg:hidden"
                    onClick={() => setOpen(false)}
                />
            )}

            <div className="lg:pl-64">
                <header className="sticky top-0 z-30 border-b border-white/10 bg-[#0a0a0b]/90 backdrop-blur-xl">
                    <div className="flex h-16 items-center gap-3 px-4 sm:px-6 lg:px-8">
                        <button
                            type="button"
                            onClick={() => setOpen(true)}
                            className="flex size-9 items-center justify-center rounded-full border border-white/10 text-white/60 lg:hidden"
                            aria-label="Open menu"
                        >
                            <Menu className="size-4" />
                        </button>

                        <div className="min-w-0">
                            <h1 className="truncate text-sm font-semibold">{title}</h1>
                            {subtitle && <p className="truncate text-[11px] text-white/40">{subtitle}</p>}
                        </div>

                        <div className="ml-auto flex items-center gap-2">{actions}</div>
                    </div>
                </header>

                <main className="px-4 py-6 sm:px-6 lg:px-8 lg:py-8">{children}</main>
            </div>

            <Toast />
        </div>
    );
}
