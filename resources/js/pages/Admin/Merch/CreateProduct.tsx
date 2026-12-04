import { Link, useForm } from '@inertiajs/react';
import { ArrowLeft, Loader2, Plus, Save, Trash2 } from 'lucide-react';

import AdminLayout from '../../../components/admin/AdminLayout';
import type { MerchCategory, MerchMockup } from '../../../types';

const CATEGORIES: Array<{ value: MerchCategory; label: string }> = [
    { value: 'apparel', label: 'Apparel' },
    { value: 'home', label: 'Home' },
    { value: 'stationery', label: 'Stationery' },
    { value: 'accessory', label: 'Accessories' },
];

const MOCKUPS: Array<{ value: MerchMockup; label: string }> = [
    { value: 'tshirt', label: 'T-shirt' },
    { value: 'hoodie', label: 'Hoodie' },
    { value: 'mug', label: 'Mug' },
    { value: 'poster', label: 'Framed poster' },
    { value: 'tote', label: 'Tote bag' },
    { value: 'cap', label: 'Cap' },
    { value: 'notebook', label: 'Notebook' },
];

const PROVIDERS = [
    { value: 'gelato', label: 'Gelato' },
    { value: 'printful', label: 'Printful' },
    { value: 'local_vendor', label: 'Local print partner' },
];

interface VariantDraft {
    sku: string;
    name: string;
    color_name: string;
    color_hex: string;
    size: string;
    price_delta: string;
    provider_sku: string;
}

function blankVariant(): VariantDraft {
    return {
        sku: '',
        name: '',
        color_name: '',
        color_hex: '#161616',
        size: '',
        price_delta: '0',
        provider_sku: '',
    };
}

export default function AdminMerchCreateProduct() {
    const form = useForm({
        name: '',
        tagline: '',
        description: '',
        category: 'apparel' as MerchCategory,
        mockup: 'tshirt' as MerchMockup,
        featured: false,
        active: true,
        print_x: '30.0',
        print_y: '23.0',
        print_width: '40.0',
        print_height: '46.0',
        print_px_width: '2400',
        print_px_height: '2760',
        bd: {
            base_price: '1890.00',
            unit_cost: '1050.00',
            shipping: '80.00',
            estimated_days_min: '3',
            estimated_days_max: '7',
        },
        global: {
            base_price: '29.00',
            unit_cost: '16.00',
            shipping: '7.00',
            estimated_days_min: '7',
            estimated_days_max: '14',
            fulfillment_provider: 'gelato',
        },
        variants: [blankVariant()],
    });

    const errors = form.errors as unknown as Record<string, string | undefined>;

    function save(event: React.FormEvent) {
        event.preventDefault();
        form.transform((data) => ({
            name: data.name,
            tagline: data.tagline,
            description: data.description,
            category: data.category,
            mockup: data.mockup,
            featured: data.featured,
            active: data.active,
            print_x: Math.round(Number(data.print_x) * 100),
            print_y: Math.round(Number(data.print_y) * 100),
            print_width: Math.round(Number(data.print_width) * 100),
            print_height: Math.round(Number(data.print_height) * 100),
            print_px_width: Math.round(Number(data.print_px_width)),
            print_px_height: Math.round(Number(data.print_px_height)),
            bd: {
                base_price_cents: Math.round(Number(data.bd.base_price) * 100),
                unit_cost_cents: Math.round(Number(data.bd.unit_cost) * 100),
                shipping_cents: Math.round(Number(data.bd.shipping) * 100),
                estimated_days_min: Number(data.bd.estimated_days_min),
                estimated_days_max: Number(data.bd.estimated_days_max),
            },
            global: {
                base_price_cents: Math.round(Number(data.global.base_price) * 100),
                unit_cost_cents: Math.round(Number(data.global.unit_cost) * 100),
                shipping_cents: Math.round(Number(data.global.shipping) * 100),
                estimated_days_min: Number(data.global.estimated_days_min),
                estimated_days_max: Number(data.global.estimated_days_max),
                fulfillment_provider: data.global.fulfillment_provider,
            },
            variants: data.variants.map((variant) => ({
                sku: variant.sku,
                name: variant.name,
                color_name: variant.color_name,
                color_hex: variant.color_hex,
                size: variant.size || null,
                price_delta_cents: Math.round(Number(variant.price_delta) * 100),
                provider_sku: variant.provider_sku || null,
            })),
        }));
        form.post('/admin/merch/products');
    }

    function setVariant(index: number, key: keyof VariantDraft, value: string) {
        form.setData(
            'variants',
            form.data.variants.map((variant, position) =>
                position === index ? { ...variant, [key]: value } : variant,
            ),
        );
    }

    return (
        <AdminLayout title="New product" subtitle="Create a print-on-demand product">
            <Link
                href="/admin/merch/products"
                className="inline-flex items-center gap-1.5 text-[11px] text-white/40 transition hover:text-white"
            >
                <ArrowLeft className="size-3.5" />
                Products
            </Link>

            <form onSubmit={save} className="mt-4 grid gap-4 xl:grid-cols-[1fr_1fr]">
                <div className="rounded-2xl border border-white/10 bg-white/[0.03] p-5">
                    <h2 className="text-sm font-semibold">Product details</h2>
                    <div className="mt-4 grid gap-3">
                        <Field label="Name" error={errors.name}>
                            <input
                                value={form.data.name}
                                onChange={(event) => form.setData('name', event.target.value)}
                                className="admin-field"
                                placeholder="Silk scarf"
                            />
                        </Field>
                        <Field label="Tagline" error={errors.tagline}>
                            <input
                                value={form.data.tagline}
                                onChange={(event) => form.setData('tagline', event.target.value)}
                                className="admin-field"
                                placeholder="Lightweight silk with a hand-rolled edge."
                            />
                        </Field>
                        <Field label="Description" error={errors.description}>
                            <textarea
                                value={form.data.description}
                                onChange={(event) => form.setData('description', event.target.value)}
                                className="admin-field min-h-28"
                            />
                        </Field>

                        <div className="grid grid-cols-2 gap-2">
                            <Field label="Category" error={errors.category}>
                                <select
                                    value={form.data.category}
                                    onChange={(event) => form.setData('category', event.target.value as MerchCategory)}
                                    className="admin-field"
                                >
                                    {CATEGORIES.map((category) => (
                                        <option key={category.value} value={category.value}>
                                            {category.label}
                                        </option>
                                    ))}
                                </select>
                            </Field>
                            <Field label="Mockup" error={errors.mockup}>
                                <select
                                    value={form.data.mockup}
                                    onChange={(event) => form.setData('mockup', event.target.value as MerchMockup)}
                                    className="admin-field"
                                >
                                    {MOCKUPS.map((mockup) => (
                                        <option key={mockup.value} value={mockup.value}>
                                            {mockup.label}
                                        </option>
                                    ))}
                                </select>
                            </Field>
                        </div>

                        <p className="text-[10px] text-white/30">
                            The mockup photo, partner SKUs, and royalty can be set on the edit screen after the product
                            is created.
                        </p>

                        <div className="grid grid-cols-2 gap-2">
                            <Field label="Print X (%)" error={errors['print_x']}>
                                <input
                                    value={form.data.print_x}
                                    onChange={(event) => form.setData('print_x', event.target.value)}
                                    className="admin-field"
                                    inputMode="decimal"
                                />
                            </Field>
                            <Field label="Print Y (%)" error={errors['print_y']}>
                                <input
                                    value={form.data.print_y}
                                    onChange={(event) => form.setData('print_y', event.target.value)}
                                    className="admin-field"
                                    inputMode="decimal"
                                />
                            </Field>
                            <Field label="Print width (%)" error={errors['print_width']}>
                                <input
                                    value={form.data.print_width}
                                    onChange={(event) => form.setData('print_width', event.target.value)}
                                    className="admin-field"
                                    inputMode="decimal"
                                />
                            </Field>
                            <Field label="Print height (%)" error={errors['print_height']}>
                                <input
                                    value={form.data.print_height}
                                    onChange={(event) => form.setData('print_height', event.target.value)}
                                    className="admin-field"
                                    inputMode="decimal"
                                />
                            </Field>
                            <Field label="Print pixels wide" error={errors['print_px_width']}>
                                <input
                                    value={form.data.print_px_width}
                                    onChange={(event) => form.setData('print_px_width', event.target.value)}
                                    className="admin-field"
                                    inputMode="numeric"
                                />
                            </Field>
                            <Field label="Print pixels high" error={errors['print_px_height']}>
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
                        Create product
                    </button>
                </div>

                <div className="space-y-4">
                    <MarketFields
                        title="Bangladesh · BDT"
                        hint="Local print partner, quoted in BDT."
                        data={form.data.bd}
                        errors={errors}
                        prefix="bd"
                        onChange={(key, value) =>
                            form.setData('bd', { ...form.data.bd, [key]: value } as typeof form.data.bd)
                        }
                    />
                    <MarketFields
                        title="International · USD"
                        hint="Converted to the BDT ledger at the configured rate."
                        data={form.data.global}
                        errors={errors}
                        prefix="global"
                        onChange={(key, value) =>
                            form.setData('global', { ...form.data.global, [key]: value } as typeof form.data.global)
                        }
                    >
                        <Field label="Fulfilment provider" error={errors['global.fulfillment_provider']}>
                            <select
                                value={form.data.global.fulfillment_provider}
                                onChange={(event) =>
                                    form.setData('global', {
                                        ...form.data.global,
                                        fulfillment_provider: event.target.value,
                                    })
                                }
                                className="admin-field"
                            >
                                {PROVIDERS.map((provider) => (
                                    <option key={provider.value} value={provider.value}>
                                        {provider.label}
                                    </option>
                                ))}
                            </select>
                        </Field>
                    </MarketFields>
                </div>

                <div className="rounded-2xl border border-white/10 bg-white/[0.03] p-5 xl:col-span-2">
                    <div className="flex items-center justify-between">
                        <div>
                            <h2 className="text-sm font-semibold">Variants</h2>
                            <p className="mt-1 text-[10px] text-white/30">
                                One row per colour and size. SKUs must be unique.
                            </p>
                        </div>
                        <button
                            type="button"
                            onClick={() => form.setData('variants', [...form.data.variants, blankVariant()])}
                            className="inline-flex items-center gap-1.5 rounded-full border border-white/15 px-3 py-1.5 text-[11px] font-semibold text-white/70 transition hover:border-white/30 hover:text-white"
                        >
                            <Plus className="size-3.5" />
                            Add variant
                        </button>
                    </div>

                    <div className="mt-4 grid gap-3">
                        {form.data.variants.map((variant, index) => (
                            <div key={index} className="rounded-xl bg-black/20 p-3">
                                <div className="grid gap-2 sm:grid-cols-2 lg:grid-cols-4">
                                    <Field label="SKU" error={errors[`variants.${index}.sku`]}>
                                        <input
                                            value={variant.sku}
                                            onChange={(event) => setVariant(index, 'sku', event.target.value)}
                                            className="admin-field"
                                            placeholder="silk-scarf-black"
                                        />
                                    </Field>
                                    <Field label="Display name" error={errors[`variants.${index}.name`]}>
                                        <input
                                            value={variant.name}
                                            onChange={(event) => setVariant(index, 'name', event.target.value)}
                                            className="admin-field"
                                            placeholder="Ink black / One size"
                                        />
                                    </Field>
                                    <Field label="Colour name" error={errors[`variants.${index}.color_name`]}>
                                        <input
                                            value={variant.color_name}
                                            onChange={(event) => setVariant(index, 'color_name', event.target.value)}
                                            className="admin-field"
                                            placeholder="Ink black"
                                        />
                                    </Field>
                                    <Field label="Colour hex" error={errors[`variants.${index}.color_hex`]}>
                                        <div className="flex items-center gap-2">
                                            <input
                                                type="color"
                                                value={variant.color_hex}
                                                onChange={(event) => setVariant(index, 'color_hex', event.target.value)}
                                                className="size-8 rounded-lg border border-white/10 bg-transparent"
                                            />
                                            <input
                                                value={variant.color_hex}
                                                onChange={(event) => setVariant(index, 'color_hex', event.target.value)}
                                                className="admin-field"
                                            />
                                        </div>
                                    </Field>
                                    <Field label="Size (optional)" error={errors[`variants.${index}.size`]}>
                                        <input
                                            value={variant.size}
                                            onChange={(event) => setVariant(index, 'size', event.target.value)}
                                            className="admin-field"
                                            placeholder="M"
                                        />
                                    </Field>
                                    <Field label="Price delta" error={errors[`variants.${index}.price_delta_cents`]}>
                                        <input
                                            value={variant.price_delta}
                                            onChange={(event) => setVariant(index, 'price_delta', event.target.value)}
                                            className="admin-field"
                                            inputMode="decimal"
                                        />
                                    </Field>
                                    <Field
                                        label="Partner SKU (optional)"
                                        error={errors[`variants.${index}.provider_sku`]}
                                    >
                                        <input
                                            value={variant.provider_sku}
                                            onChange={(event) => setVariant(index, 'provider_sku', event.target.value)}
                                            className="admin-field"
                                            placeholder="Gelato UID / Printful id"
                                        />
                                    </Field>
                                    <div className="flex items-end">
                                        <button
                                            type="button"
                                            disabled={form.data.variants.length === 1}
                                            onClick={() =>
                                                form.setData(
                                                    'variants',
                                                    form.data.variants.filter((_, position) => position !== index),
                                                )
                                            }
                                            className="inline-flex h-9 items-center gap-1.5 rounded-full border border-red-400/20 px-3 text-[11px] font-semibold text-red-300/70 transition hover:border-red-400/40 hover:text-red-200 disabled:cursor-not-allowed disabled:opacity-30"
                                        >
                                            <Trash2 className="size-3.5" />
                                            Remove
                                        </button>
                                    </div>
                                </div>
                            </div>
                        ))}
                    </div>
                </div>
            </form>
        </AdminLayout>
    );
}

function MarketFields({
    title,
    hint,
    data,
    errors,
    prefix,
    onChange,
    children,
}: {
    title: string;
    hint: string;
    data: {
        base_price: string;
        unit_cost: string;
        shipping: string;
        estimated_days_min: string;
        estimated_days_max: string;
    };
    errors: Record<string, string | undefined>;
    prefix: string;
    onChange: (key: keyof typeof data, value: string) => void;
    children?: React.ReactNode;
}) {
    return (
        <div className="rounded-2xl border border-white/10 bg-white/[0.03] p-5">
            <h2 className="text-sm font-semibold">{title}</h2>
            <p className="mt-1 text-[10px] text-white/30">{hint}</p>

            <div className="mt-4 grid grid-cols-2 gap-3">
                <Field label="Retail price" error={errors[`${prefix}.base_price_cents`]}>
                    <input
                        value={data.base_price}
                        onChange={(event) => onChange('base_price', event.target.value)}
                        className="admin-field"
                        inputMode="decimal"
                    />
                </Field>
                <Field label="Production cost" error={errors[`${prefix}.unit_cost_cents`]}>
                    <input
                        value={data.unit_cost}
                        onChange={(event) => onChange('unit_cost', event.target.value)}
                        className="admin-field"
                        inputMode="decimal"
                    />
                </Field>
                <Field label="Shipping" error={errors[`${prefix}.shipping_cents`]}>
                    <input
                        value={data.shipping}
                        onChange={(event) => onChange('shipping', event.target.value)}
                        className="admin-field"
                        inputMode="decimal"
                    />
                </Field>
                <div className="grid grid-cols-2 gap-2">
                    <Field label="Days min" error={errors[`${prefix}.estimated_days_min`]}>
                        <input
                            value={data.estimated_days_min}
                            onChange={(event) => onChange('estimated_days_min', event.target.value)}
                            className="admin-field"
                            inputMode="numeric"
                        />
                    </Field>
                    <Field label="Days max" error={errors[`${prefix}.estimated_days_max`]}>
                        <input
                            value={data.estimated_days_max}
                            onChange={(event) => onChange('estimated_days_max', event.target.value)}
                            className="admin-field"
                            inputMode="numeric"
                        />
                    </Field>
                </div>
                {children}
            </div>
        </div>
    );
}

function Field({ label, error, children }: { label: string; error?: string; children: React.ReactNode }) {
    return (
        <label className="block">
            <span className="text-[10px] font-semibold uppercase tracking-[0.14em] text-white/35">{label}</span>
            <div className="mt-1.5">{children}</div>
            {error && <p className="mt-1 text-[10px] text-red-400">{error}</p>}
        </label>
    );
}
