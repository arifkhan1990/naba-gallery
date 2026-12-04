import { useEffect, useState, type ReactNode } from 'react';
import { Link, router, usePage } from '@inertiajs/react';
import {
    Gavel,
    Heart,
    Images,
    Info,
    LayoutGrid,
    LogIn,
    LogOut,
    Menu,
    Presentation,
    Shield,
    ShoppingBag,
    UserRound,
    Wallet,
    X,
} from 'lucide-react';

import type { SharedProps } from '../types';
import { cn, initials } from '../lib/utils';
import { legalNavigation } from '../lib/legal';
import BrandLogo from './BrandLogo';
import ThemeToggle from './ThemeToggle';
import Toast from './Toast';

interface Props {
    children: ReactNode;
    wide?: boolean;
}

const baseNavigation = [
    { href: '/', label: 'Explore', icon: LayoutGrid },
    { href: '/exhibitions', label: 'Exhibitions', icon: Presentation },
    { href: '/merch', label: 'Merch', icon: ShoppingBag },
    { href: '/collections', label: 'Collections', icon: Images },
    { href: '/favorites', label: 'Favorites', icon: Heart },
    { href: '/about', label: 'About', icon: Info },
];

export default function Layout({ children, wide = false }: Props) {
    const page = usePage();
    const props = page.props as unknown as SharedProps;
    const user = props.auth?.user ?? null;
    const favorites = props.favorite_ids?.length ?? 0;
    const liveExhibitions = props.live_exhibitions_count ?? 0;
    const bidAlerts = props.bid_alerts ?? 0;
    const navigation = user ? [...baseNavigation, { href: '/my-bids', label: 'My bids', icon: Gavel }] : baseNavigation;
    const accountNavigation = user
        ? [
              { href: '/studio', label: 'Studio', icon: UserRound },
              { href: '/studio/wallet', label: 'Wallet', icon: Wallet },
              { href: '/merch/orders', label: 'Merch orders', icon: ShoppingBag },
              ...(props.merch_vendor ? [{ href: '/vendor/orders', label: 'Print queue', icon: LayoutGrid }] : []),
          ]
        : [];
    const [menuOpen, setMenuOpen] = useState(false);

    useEffect(() => {
        setMenuOpen(false);
    }, [page.url]);

    function logout() {
        router.post('/logout');
    }

    return (
        <div className="flex min-h-screen flex-col">
            <header className="sticky top-0 z-50 border-b border-line/60 bg-canvas/80 backdrop-blur-xl">
                <div className="mx-auto flex h-16 w-full max-w-[1600px] items-center gap-3 px-4 sm:px-6 lg:px-8">
                    <Link href="/" className="flex items-center transition hover:opacity-75">
                        <BrandLogo size="md" />
                    </Link>

                    <nav className="ml-6 hidden items-center gap-1 md:flex">
                        {navigation.map((item) => {
                            const active = item.href === '/' ? page.url === '/' : page.url.startsWith(item.href);

                            return (
                                <Link
                                    key={item.href}
                                    href={item.href}
                                    className={cn(
                                        'relative rounded-full px-3.5 py-2 text-sm font-medium transition',
                                        active ? 'bg-panel text-ink' : 'text-muted hover:bg-panel/60 hover:text-ink',
                                    )}
                                >
                                    {item.label}
                                    {item.href === '/exhibitions' && liveExhibitions > 0 && (
                                        <span
                                            className="ml-1.5 inline-flex size-1.5 rounded-full bg-red-500"
                                            aria-label={`${liveExhibitions} exhibitions live now`}
                                        />
                                    )}
                                    {item.href === '/favorites' && favorites > 0 && (
                                        <span className="ml-1.5 rounded-full bg-accent px-1.5 py-0.5 text-[10px] font-bold text-accent-ink">
                                            {favorites}
                                        </span>
                                    )}
                                    {item.href === '/my-bids' && bidAlerts > 0 && (
                                        <span className="ml-1.5 rounded-full bg-red-500 px-1.5 py-0.5 text-[10px] font-bold text-white">
                                            {bidAlerts}
                                        </span>
                                    )}
                                </Link>
                            );
                        })}
                    </nav>

                    <div className="ml-auto flex items-center gap-2">
                        {user?.is_admin && (
                            <Link
                                href="/admin"
                                className="hidden items-center gap-1.5 rounded-full border border-line px-3 py-2 text-xs font-semibold text-muted transition hover:border-ink/30 hover:text-ink sm:flex"
                            >
                                <Shield className="size-3.5" />
                                Admin
                            </Link>
                        )}

                        {user ? (
                            <div className="hidden items-center gap-1.5 sm:flex">
                                <Link
                                    href="/merch/orders"
                                    aria-label="Merch orders"
                                    className="flex size-9 items-center justify-center rounded-full border border-line bg-surface/70 text-muted transition hover:border-ink/30 hover:text-ink"
                                >
                                    <ShoppingBag className="size-4" />
                                </Link>
                                <Link
                                    href="/studio/wallet"
                                    aria-label="Wallet"
                                    className="flex size-9 items-center justify-center rounded-full border border-line bg-surface/70 text-muted transition hover:border-ink/30 hover:text-ink"
                                >
                                    <Wallet className="size-4" />
                                </Link>
                                <Link
                                    href="/studio"
                                    className="flex items-center gap-2 rounded-full border border-line bg-surface/70 py-1.5 pl-1.5 pr-3 text-left transition hover:border-ink/30"
                                >
                                    <span className="flex size-6 items-center justify-center rounded-full bg-accent text-[10px] font-bold text-accent-ink">
                                        {initials(user.name)}
                                    </span>
                                    <span className="max-w-24 truncate text-xs font-semibold">{user.name}</span>
                                </Link>
                                <button
                                    type="button"
                                    onClick={logout}
                                    aria-label="Sign out"
                                    className="flex size-9 items-center justify-center rounded-full border border-line bg-surface/70 text-muted transition hover:border-red-300 hover:text-red-500"
                                >
                                    <LogOut className="size-4" />
                                </button>
                            </div>
                        ) : (
                            <Link
                                href="/login"
                                className="hidden h-9 items-center gap-1.5 rounded-full bg-ink px-4 text-xs font-semibold text-canvas transition hover:bg-accent hover:text-accent-ink sm:flex"
                            >
                                <LogIn className="size-3.5" />
                                Sign in
                            </Link>
                        )}

                        <Link
                            href="/favorites"
                            aria-label="Favorites"
                            className="relative flex size-9 items-center justify-center rounded-full border border-line bg-surface/70 text-muted transition hover:border-ink/30 hover:text-ink md:hidden"
                        >
                            <Heart className="size-4" />
                            {favorites > 0 && (
                                <span className="absolute -right-0.5 -top-0.5 flex size-4 items-center justify-center rounded-full bg-accent text-[9px] font-bold text-accent-ink">
                                    {favorites > 9 ? '9+' : favorites}
                                </span>
                            )}
                        </Link>
                        <ThemeToggle />
                        <button
                            type="button"
                            onClick={() => setMenuOpen((open) => !open)}
                            aria-label="Toggle navigation"
                            className="flex size-9 items-center justify-center rounded-full border border-line bg-surface/70 text-muted transition hover:text-ink md:hidden"
                        >
                            {menuOpen ? <X className="size-4" /> : <Menu className="size-4" />}
                        </button>
                    </div>
                </div>

                {menuOpen && (
                    <div className="animate-fade-in border-t border-line bg-canvas px-4 py-3 md:hidden">
                        <nav className="mx-auto flex max-w-[1600px] flex-col">
                            {navigation.map((item) => {
                                const Icon = item.icon;

                                return (
                                    <Link
                                        key={item.href}
                                        href={item.href}
                                        className="flex items-center gap-3 rounded-xl px-3 py-3 text-sm font-medium text-muted transition hover:bg-panel hover:text-ink"
                                    >
                                        <Icon className="size-4" />
                                        {item.label}
                                        {item.href === '/exhibitions' && liveExhibitions > 0 && (
                                            <span className="ml-auto inline-flex items-center gap-1 text-[10px] font-semibold uppercase tracking-wide text-red-500">
                                                <span className="size-1.5 rounded-full bg-red-500" />
                                                Live
                                            </span>
                                        )}
                                        {item.href === '/favorites' && favorites > 0 && (
                                            <span className="ml-auto rounded-full bg-accent px-2 py-0.5 text-[10px] font-bold text-accent-ink">
                                                {favorites}
                                            </span>
                                        )}
                                        {item.href === '/my-bids' && bidAlerts > 0 && (
                                            <span className="ml-auto rounded-full bg-red-500 px-2 py-0.5 text-[10px] font-bold text-white">
                                                {bidAlerts}
                                            </span>
                                        )}
                                    </Link>
                                );
                            })}
                            {accountNavigation.map((item) => {
                                const Icon = item.icon;

                                return (
                                    <Link
                                        key={item.href}
                                        href={item.href}
                                        className="flex items-center gap-3 rounded-xl px-3 py-3 text-sm font-medium text-muted transition hover:bg-panel hover:text-ink"
                                    >
                                        <Icon className="size-4" />
                                        {item.label}
                                    </Link>
                                );
                            })}
                            {!user && (
                                <Link
                                    href="/login"
                                    className="flex items-center gap-3 rounded-xl px-3 py-3 text-sm font-medium text-accent transition hover:bg-panel"
                                >
                                    <LogIn className="size-4" />
                                    Sign in
                                </Link>
                            )}
                            {user?.is_admin && (
                                <Link
                                    href="/admin"
                                    className="flex items-center gap-3 rounded-xl px-3 py-3 text-sm font-medium text-muted transition hover:bg-panel hover:text-ink"
                                >
                                    <Shield className="size-4" />
                                    Admin panel
                                </Link>
                            )}
                            {user && (
                                <button
                                    type="button"
                                    onClick={logout}
                                    className="flex items-center gap-3 rounded-xl px-3 py-3 text-left text-sm font-medium text-muted transition hover:bg-panel hover:text-ink"
                                >
                                    <LogOut className="size-4" />
                                    Sign out
                                </button>
                            )}
                        </nav>
                    </div>
                )}
            </header>

            <main className={cn('flex-1', wide ? 'w-full' : 'mx-auto w-full max-w-7xl px-4 sm:px-6 lg:px-8')}>
                {children}
            </main>

            <footer className="mt-24 border-t border-line/70">
                <div className="mx-auto grid w-full max-w-[1600px] gap-10 px-4 py-12 sm:px-6 md:grid-cols-2 lg:grid-cols-4 lg:px-8">
                    <div>
                        <BrandLogo size="lg" />
                        <p className="mt-4 max-w-xs text-sm leading-relaxed text-muted">
                            A living archive of remarkable photographs, collected from the open web and stored with
                            care.
                        </p>
                    </div>

                    <div className="flex flex-col gap-2 text-sm">
                        <span className="text-[11px] font-semibold uppercase tracking-[0.2em] text-muted">Browse</span>
                        {navigation.map((item) => (
                            <Link
                                key={item.href}
                                href={item.href}
                                className="w-fit text-muted transition hover:text-ink"
                            >
                                {item.label}
                            </Link>
                        ))}
                    </div>

                    <div className="flex flex-col gap-2 text-sm">
                        <span className="text-[11px] font-semibold uppercase tracking-[0.2em] text-muted">
                            Sources & credits
                        </span>
                        <a
                            href="https://picsum.photos"
                            target="_blank"
                            rel="noreferrer"
                            className="w-fit text-muted transition hover:text-ink"
                        >
                            Picsum / Unsplash
                        </a>
                        <a
                            href="https://openverse.org"
                            target="_blank"
                            rel="noreferrer"
                            className="w-fit text-muted transition hover:text-ink"
                        >
                            Openverse
                        </a>
                        <a
                            href="https://commons.wikimedia.org"
                            target="_blank"
                            rel="noreferrer"
                            className="w-fit text-muted transition hover:text-ink"
                        >
                            Wikimedia Commons
                        </a>
                        <a
                            href="https://www.clevelandart.org/open-access"
                            target="_blank"
                            rel="noreferrer"
                            className="w-fit text-muted transition hover:text-ink"
                        >
                            Cleveland Museum of Art
                        </a>
                        <a
                            href="https://www.metmuseum.org/art/collection"
                            target="_blank"
                            rel="noreferrer"
                            className="w-fit text-muted transition hover:text-ink"
                        >
                            The Met
                        </a>
                        <a
                            href="https://images.nasa.gov"
                            target="_blank"
                            rel="noreferrer"
                            className="w-fit text-muted transition hover:text-ink"
                        >
                            NASA
                        </a>
                        <Link href="/about" className="mt-1 w-fit text-muted transition hover:text-ink">
                            All sources & credits
                        </Link>
                        <p className="mt-2 max-w-xs text-xs leading-relaxed text-muted">
                            Photographs remain the property of their creators and are shown under the license recorded
                            on each photo page.
                        </p>
                    </div>

                    <div className="flex flex-col gap-2 text-sm">
                        <span className="text-[11px] font-semibold uppercase tracking-[0.2em] text-muted">Legal</span>
                        {legalNavigation.slice(0, 6).map((item) => (
                            <Link
                                key={item.href}
                                href={item.href}
                                className="w-fit text-muted transition hover:text-ink"
                            >
                                {item.label}
                            </Link>
                        ))}
                        <Link
                            href="/legal"
                            className="mt-1 w-fit font-medium text-ink underline decoration-line underline-offset-4"
                        >
                            All policies
                        </Link>
                        <p className="mt-2 max-w-xs text-xs leading-relaxed text-muted">
                            By using Naba Gallery you agree to our Terms, Privacy Policy, and Acceptable Use Policy. You
                            must be 18 or older.
                        </p>
                    </div>
                </div>

                <div className="mx-auto flex w-full max-w-[1600px] flex-col gap-2 border-t border-line/70 px-4 py-5 text-xs text-muted sm:flex-row sm:items-center sm:justify-between sm:px-6 lg:px-8">
                    <span>
                        © {new Date().getFullYear()} Naba Gallery · Operated by Naba Solution, Dhaka, Bangladesh
                    </span>
                    <span>Built with Laravel for Rust, Inertia, React, and Tailwind.</span>
                </div>
            </footer>

            <Toast />
        </div>
    );
}
