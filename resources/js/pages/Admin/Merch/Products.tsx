import { Link } from '@inertiajs/react';
import { ArrowUpRight, Pencil, Plus, ShoppingBag } from 'lucide-react';

import AdminLayout from '../../../components/admin/AdminLayout';
import type { AdminMerchProduct } from '../../../types';
import { formatMoney } from '../../../lib/utils';

interface Props {
    products: AdminMerchProduct[];
}

export default function AdminMerchProducts({ products }: Props) {
    return (
        <AdminLayout title="Merch products" subtitle="Catalogue, pricing, and production status">
            <div className="flex items-center justify-between">
                <p className="text-xs text-white/40">
                    {products.length} products · prices are stored in each market's currency
                </p>
                <div className="flex items-center gap-2">
                    <Link
                        href="/admin/merch/products/create"
                        className="inline-flex items-center gap-1.5 rounded-full bg-white px-3 py-1.5 text-[11px] font-semibold text-black transition hover:bg-[#f2b34b]"
                    >
                        <Plus className="size-3.5" />
                        New product
                    </Link>
                    <Link
                        href="/admin/merch/orders"
                        className="inline-flex items-center gap-1.5 rounded-full border border-white/15 px-3 py-1.5 text-[11px] font-semibold text-white/70 transition hover:border-white/30 hover:text-white"
                    >
                        <ShoppingBag className="size-3.5" />
                        Orders
                    </Link>
                </div>
            </div>

            <div className="mt-4 grid gap-3 lg:grid-cols-2">
                {products.map((product) => {
                    const bd = product.market_configs.find((market) => market.region === 'bd');
                    const global = product.market_configs.find((market) => market.region === 'global');

                    return (
                        <article key={product.id} className="rounded-2xl border border-white/10 bg-white/[0.03] p-4">
                            <div className="flex items-start justify-between gap-3">
                                <div>
                                    <div className="flex items-center gap-2">
                                        <h2 className="text-sm font-semibold">{product.name}</h2>
                                        {!product.featured && (
                                            <span className="rounded-full bg-white/5 px-2 py-0.5 text-[9px] font-semibold uppercase tracking-wide text-white/40">
                                                Standard
                                            </span>
                                        )}
                                    </div>
                                    <p className="mt-1 text-[11px] text-white/40">
                                        /{product.slug} · {product.mockup} · {product.category}
                                    </p>
                                </div>
                                <div className="flex items-center gap-1.5">
                                    <Link
                                        href={`/merch/${product.slug}`}
                                        target="_blank"
                                        className="flex size-8 items-center justify-center rounded-full border border-white/10 text-white/50 transition hover:border-white/25 hover:text-white"
                                        aria-label="Preview"
                                    >
                                        <ArrowUpRight className="size-3.5" />
                                    </Link>
                                    <Link
                                        href={`/admin/merch/products/${product.id}/edit`}
                                        className="flex size-8 items-center justify-center rounded-full border border-white/10 text-white/50 transition hover:border-white/25 hover:text-white"
                                        aria-label="Edit"
                                    >
                                        <Pencil className="size-3.5" />
                                    </Link>
                                </div>
                            </div>

                            <div className="mt-4 grid grid-cols-2 gap-2 text-[11px]">
                                <div className="rounded-xl bg-black/20 px-3 py-2">
                                    <p className="text-white/35">Bangladesh</p>
                                    <p className="mt-1 font-semibold text-white/80">
                                        {bd ? formatMoney(bd.base_price_cents, bd.currency) : '—'}
                                    </p>
                                    <p className="text-[10px] text-white/30">
                                        {bd ? `${bd.estimated_days_min}–${bd.estimated_days_max} days` : 'No market'}
                                    </p>
                                </div>
                                <div className="rounded-xl bg-black/20 px-3 py-2">
                                    <p className="text-white/35">International</p>
                                    <p className="mt-1 font-semibold text-white/80">
                                        {global ? formatMoney(global.base_price_cents, global.currency) : '—'}
                                    </p>
                                    <p className="text-[10px] text-white/30">
                                        {global
                                            ? `${global.estimated_days_min}–${global.estimated_days_max} days · ${global.fulfillment_provider}`
                                            : 'No market'}
                                    </p>
                                </div>
                            </div>

                            <div className="mt-3 flex items-center gap-3 text-[10px] text-white/30">
                                <span>{product.variants.length} variants</span>
                                <span>
                                    Print {product.print_width / 100}% × {product.print_height / 100}%
                                </span>
                            </div>
                        </article>
                    );
                })}
            </div>
        </AdminLayout>
    );
}
