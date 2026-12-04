import { Link, useForm } from '@inertiajs/react';
import { ArrowLeft, Check, Loader2, Plus, Save } from 'lucide-react';

import AdminLayout from '../../../components/admin/AdminLayout';
import type { AdminMerchMarket, AdminMerchProduct } from '../../../types';
import { formatMoney } from '../../../lib/utils';

interface Props {
    product: AdminMerchProduct;
}

export default function AdminMerchEditProduct({ product }: Props) {
    const form = useForm({
        name: product.name,
        tagline: product.tagline ?? '',
        description: product.description ?? '',
        featured: product.featured,
        active: product.active,
        mockup_image: null as File | null,
        print_x: (product.print_x / 100).toFixed(1),
        print_y: (product.print_y / 100).toFixed(1),
        print_width: (product.print_width / 100).toFixed(1),
        print_height: (product.print_height / 100).toFixed(1),
        print_px_width: String(product.print_px_width),
        print_px_height: String(product.print_px_height),
    });

    function save(event: React.FormEvent) {
        event.preventDefault();
        form.transform((data) => ({
            ...data,
            _method: 'put',
            print_x: Math.round(Number(data.print_x) * 100),
            print_y: Math.round(Number(data.print_y) * 100),
            print_width: Math.round(Number(data.print_width) * 100),
            print_height: Math.round(Number(data.print_height) * 100),
            print_px_width: Number(data.print_px_width),
            print_px_height: Number(data.print_px_height),
        }));
        form.post(`/admin/merch/products/${product.id}`, { forceFormData: true });
    }

    return (
        <AdminLayout title="Edit product" subtitle={`/${product.slug}`}>
            <Link
                href="/admin/merch/products"
                className="inline-flex items-center gap-1.5 text-[11px] text-white/40 transition hover:text-white"
            >
                <ArrowLeft className="size-3.5" />
                Products
            </Link>

            <div className="mt-4 grid gap-4 xl:grid-cols-[1fr_1fr]">
                <form onSubmit={save} className="rounded-2xl border border-white/10 bg-white/[0.03] p-5">
                    <h2 className="text-sm font-semibold">Product details</h2>
                    <div className="mt-4 grid gap-3">
                        <Field label="Name">
                            <input
                                value={form.data.name}
                                onChange={(event) => form.setData('name', event.target.value)}
                                className="admin-field"
                            />
                        </Field>
                        <Field label="Tagline">
                            <input
                                value={form.data.tagline}
                                onChange={(event) => form.setData('tagline', event.target.value)}
                                className="admin-field"
                            />
                        </Field>
                        <Field label="Description">
                            <textarea
                                value={form.data.description}
                                onChange={(event) => form.setData('description', event.target.value)}
                                className="admin-field min-h-28"
                            />
                        </Field>
                        <Field label="Mockup photograph">
                            <input
                                type="file"
                                accept="image/*"
                                onChange={(event) => form.setData('mockup_image', event.target.files?.[0] ?? null)}
                                className="admin-field file:mr-3 file:rounded-full file:border-0 file:bg-white/10 file:px-3 file:py-1 file:text-[11px] file:text-white/70"
                            />
                            <p className="mt-1 text-[10px] text-white/30">
                                A square product photo with a clean print panel. Fallback is the built-in SVG
                                silhouette.
                            </p>
                        </Field>

                        <div className="grid grid-cols-2 gap-2">
                            <Field label="Print X (% of mockup)">
                                <input
                                    value={form.data.print_x}
                                    onChange={(event) => form.setData('print_x', event.target.value)}
                                    className="admin-field"
                                    inputMode="decimal"
                                />
                            </Field>
                            <Field label="Print Y (%)">
                                <input
                                    value={form.data.print_y}
                                    onChange={(event) => form.setData('print_y', event.target.value)}
                                    className="admin-field"
                                    inputMode="decimal"
                                />
                            </Field>
                            <Field label="Print width (%)">
                                <input
                                    value={form.data.print_width}
                                    onChange={(event) => form.setData('print_width', event.target.value)}
                                    className="admin-field"
                                    inputMode="decimal"
                                />
                            </Field>
                            <Field label="Print height (%)">
                                <input
                                    value={form.data.print_height}
                                    onChange={(event) => form.setData('print_height', event.target.value)}
                                    className="admin-field"
                                    inputMode="decimal"
                                />
                            </Field>
                            <Field label="Print pixels wide">
                                <input
                                    value={form.data.print_px_width}
                                    onChange={(event) => form.setData('print_px_width', event.target.value)}
                                    className="admin-field"
                                    inputMode="numeric"
                                />
                            </Field>
                            <Field label="Print pixels high">
                                <input
                                    value={form.data.print_px_height}
                                    onChange={(event) => form.setData('print_px_height', event.target.value)}
                                    className="admin-field"
                                    inputMode="numeric"
                                />
                            </Field>
                        </div>

                        <div className="flex flex-wrap gap-4 pt-1">
                            <label className="flex items-center gap-2 text-xs text-white/60">
                                <input
                                    type="checkbox"
                                    checked={form.data.featured}
                                    onChange={(event) => form.setData('featured', event.target.checked)}
                                    className="size-4 accent-[#f2b34b]"
                                />
                                Featured in the studio
                            </label>
                            <label className="flex items-center gap-2 text-xs text-white/60">
                                <input
                                    type="checkbox"
                                    checked={form.data.active}
                                    onChange={(event) => form.setData('active', event.target.checked)}
                                    className="size-4 accent-[#f2b34b]"
                                />
                                Available for sale
                            </label>
                        </div>
                    </div>
                    <button
                        type="submit"
                        disabled={form.processing}
                        className="mt-4 inline-flex h-9 items-center gap-1.5 rounded-full bg-white px-4 text-[11px] font-semibold text-black transition hover:bg-[#f2b34b] disabled:opacity-50"
                    >
                        {form.processing ? (
                            <Loader2 className="size-3.5 animate-spin" />
                        ) : (
                            <Save className="size-3.5" />
                        )}
                        Save product
                    </button>
                </form>

                <div className="space-y-4">
                    {product.market_configs.map((market) => (
                        <MarketForm key={market.id} market={market} />
                    ))}
                </div>
            </div>

            <div className="mt-6 rounded-2xl border border-white/10 bg-white/[0.03] p-5">
                <h2 className="text-sm font-semibold">Variants</h2>
                <div className="mt-3">
                    <AddVariantForm productId={product.id} />
                </div>
                <div className="mt-3 grid gap-2 sm:grid-cols-2 lg:grid-cols-3">
                    {product.variants.map((variant) => (
                        <VariantForm key={variant.id} variant={variant} />
                    ))}
                </div>
            </div>
        </AdminLayout>
    );
}

function MarketForm({ market }: { market: AdminMerchMarket }) {
    const form = useForm({
        base_price: (market.base_price_cents / 100).toFixed(2),
        unit_cost: (market.unit_cost_cents / 100).toFixed(2),
        shipping: (market.shipping_cents / 100).toFixed(2),
        estimated_days_min: String(market.estimated_days_min),
        estimated_days_max: String(market.estimated_days_max),
        active: market.active,
    });

    function save(event: React.FormEvent) {
        event.preventDefault();
        form.transform((data) => ({
            ...data,
            base_price_cents: Math.round(Number(data.base_price) * 100),
            unit_cost_cents: Math.round(Number(data.unit_cost) * 100),
            shipping_cents: Math.round(Number(data.shipping) * 100),
            estimated_days_min: Number(data.estimated_days_min),
            estimated_days_max: Number(data.estimated_days_max),
        }));
        form.put(`/admin/merch/markets/${market.id}`);
    }

    return (
        <form onSubmit={save} className="rounded-2xl border border-white/10 bg-white/[0.03] p-5">
            <div className="flex items-center justify-between">
                <h2 className="text-sm font-semibold capitalize">
                    {market.region === 'bd' ? 'Bangladesh' : 'International'} · {market.currency}
                </h2>
                <span className="rounded-full bg-white/5 px-2 py-0.5 text-[10px] text-white/40">
                    {market.fulfillment_provider}
                </span>
            </div>

            <div className="mt-4 grid grid-cols-2 gap-3">
                <Field label="Retail price">
                    <input
                        value={form.data.base_price}
                        onChange={(event) => form.setData('base_price', event.target.value)}
                        className="admin-field"
                        inputMode="decimal"
                    />
                </Field>
                <Field label="Production cost">
                    <input
                        value={form.data.unit_cost}
                        onChange={(event) => form.setData('unit_cost', event.target.value)}
                        className="admin-field"
                        inputMode="decimal"
                    />
                </Field>
                <Field label="Shipping">
                    <input
                        value={form.data.shipping}
                        onChange={(event) => form.setData('shipping', event.target.value)}
                        className="admin-field"
                        inputMode="decimal"
                    />
                </Field>
                <div className="grid grid-cols-2 gap-2">
                    <Field label="Days min">
                        <input
                            value={form.data.estimated_days_min}
                            onChange={(event) => form.setData('estimated_days_min', event.target.value)}
                            className="admin-field"
                            inputMode="numeric"
                        />
                    </Field>
                    <Field label="Days max">
                        <input
                            value={form.data.estimated_days_max}
                            onChange={(event) => form.setData('estimated_days_max', event.target.value)}
                            className="admin-field"
                            inputMode="numeric"
                        />
                    </Field>
                </div>
            </div>

            <div className="mt-3 flex items-center justify-between">
                <label className="flex items-center gap-2 text-xs text-white/60">
                    <input
                        type="checkbox"
                        checked={form.data.active}
                        onChange={(event) => form.setData('active', event.target.checked)}
                        className="size-4 accent-[#f2b34b]"
                    />
                    Market active
                </label>
                <button
                    type="submit"
                    disabled={form.processing}
                    className="inline-flex h-8 items-center gap-1.5 rounded-full bg-white px-3 text-[11px] font-semibold text-black transition hover:bg-[#f2b34b] disabled:opacity-50"
                >
                    {form.processing ? <Loader2 className="size-3.5 animate-spin" /> : <Check className="size-3.5" />}
                    Save market
                </button>
            </div>

            <p className="mt-2 text-[10px] text-white/30">
                Margin {formatMoney(market.base_price_cents - market.unit_cost_cents, market.currency)}
            </p>
        </form>
    );
}

function AddVariantForm({ productId }: { productId: number }) {
    const form = useForm({
        sku: '',
        name: '',
        color_name: '',
        color_hex: '#161616',
        size: '',
        price_delta: '0',
        provider_sku: '',
    });

    function save(event: React.FormEvent) {
        event.preventDefault();
        form.transform((data) => ({
            ...data,
            size: data.size || null,
            price_delta_cents: Math.round(Number(data.price_delta) * 100),
            provider_sku: data.provider_sku || null,
        }));
        form.post(`/admin/merch/products/${productId}/variants`, {
            preserveScroll: true,
            onSuccess: () => form.reset(),
        });
    }

    return (
        <form onSubmit={save} className="rounded-xl border border-dashed border-white/15 p-3">
            <div className="grid gap-2 sm:grid-cols-2 lg:grid-cols-4">
                <Field label="SKU">
                    <input
                        value={form.data.sku}
                        onChange={(event) => form.setData('sku', event.target.value)}
                        className="admin-field"
                        placeholder="tee-black-xxl"
                    />
                </Field>
                <Field label="Display name">
                    <input
                        value={form.data.name}
                        onChange={(event) => form.setData('name', event.target.value)}
                        className="admin-field"
                        placeholder="Ink black / XXL"
                    />
                </Field>
                <Field label="Colour name">
                    <input
                        value={form.data.color_name}
                        onChange={(event) => form.setData('color_name', event.target.value)}
                        className="admin-field"
                        placeholder="Ink black"
                    />
                </Field>
                <Field label="Colour hex">
                    <div className="flex items-center gap-2">
                        <input
                            type="color"
                            value={form.data.color_hex}
                            onChange={(event) => form.setData('color_hex', event.target.value)}
                            className="size-8 rounded-lg border border-white/10 bg-transparent"
                        />
                        <input
                            value={form.data.color_hex}
                            onChange={(event) => form.setData('color_hex', event.target.value)}
                            className="admin-field"
                        />
                    </div>
                </Field>
                <Field label="Size (optional)">
                    <input
                        value={form.data.size}
                        onChange={(event) => form.setData('size', event.target.value)}
                        className="admin-field"
                        placeholder="XXL"
                    />
                </Field>
                <Field label="Price delta">
                    <input
                        value={form.data.price_delta}
                        onChange={(event) => form.setData('price_delta', event.target.value)}
                        className="admin-field"
                        inputMode="decimal"
                    />
                </Field>
                <Field label="Partner SKU (optional)">
                    <input
                        value={form.data.provider_sku}
                        onChange={(event) => form.setData('provider_sku', event.target.value)}
                        className="admin-field"
                        placeholder="Gelato UID / Printful id"
                    />
                </Field>
                <div className="flex items-end">
                    <button
                        type="submit"
                        disabled={form.processing}
                        className="inline-flex h-9 items-center gap-1.5 rounded-full bg-white/10 px-3 text-[11px] font-semibold text-white/70 transition hover:bg-white/20 disabled:opacity-50"
                    >
                        {form.processing ? (
                            <Loader2 className="size-3.5 animate-spin" />
                        ) : (
                            <Plus className="size-3.5" />
                        )}
                        Add variant
                    </button>
                </div>
            </div>

            {Object.entries(form.errors).map(([field, message]) => (
                <p key={field} className="mt-2 text-[10px] text-red-400">
                    {field}: {message}
                </p>
            ))}
        </form>
    );
}

function Field({ label, children }: { label: string; children: React.ReactNode }) {
    return (
        <label className="block">
            <span className="text-[10px] font-semibold uppercase tracking-[0.14em] text-white/35">{label}</span>
            <div className="mt-1.5">{children}</div>
        </label>
    );
}

function VariantForm({ variant }: { variant: AdminMerchProduct['variants'][number] }) {
    const form = useForm({
        provider_sku: variant.provider_sku ?? '',
        price_delta: (variant.price_delta_cents / 100).toFixed(2),
        active: variant.active,
    });

    function save(event: React.FormEvent) {
        event.preventDefault();
        form.transform((data) => ({
            ...data,
            price_delta_cents: Math.round(Number(data.price_delta) * 100),
        }));
        form.put(`/admin/merch/variants/${variant.id}`);
    }

    return (
        <form onSubmit={save} className="rounded-xl bg-black/20 p-3 text-[11px]">
            <div className="flex items-center gap-2">
                <span
                    className="size-3.5 rounded-full border border-white/20"
                    style={{ backgroundColor: variant.color_hex }}
                />
                <span className="text-white/70">{variant.name}</span>
                <span className="ml-auto text-white/25">{variant.sku}</span>
            </div>
            <div className="mt-2 grid gap-2 sm:grid-cols-2">
                <input
                    value={form.data.provider_sku}
                    onChange={(event) => form.setData('provider_sku', event.target.value)}
                    className="admin-field"
                    placeholder="Gelato product UID / Printful variant id"
                />
                <input
                    value={form.data.price_delta}
                    onChange={(event) => form.setData('price_delta', event.target.value)}
                    className="admin-field"
                    inputMode="decimal"
                    placeholder="Price delta"
                />
            </div>
            <div className="mt-2 flex items-center justify-between">
                <label className="flex items-center gap-2 text-white/50">
                    <input
                        type="checkbox"
                        checked={form.data.active}
                        onChange={(event) => form.setData('active', event.target.checked)}
                        className="size-3.5 accent-[#f2b34b]"
                    />
                    Active
                </label>
                <button
                    type="submit"
                    disabled={form.processing}
                    className="rounded-full bg-white/10 px-2.5 py-1 text-[10px] font-semibold text-white/70 transition hover:bg-white/20 disabled:opacity-50"
                >
                    Save variant
                </button>
            </div>
        </form>
    );
}
