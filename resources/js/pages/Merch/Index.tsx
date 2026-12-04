import { useMemo, useState } from 'react';
import { Link } from '@inertiajs/react';
import { ArrowRight, Globe2, Package, Palette, Sparkles, Truck, Wand2 } from 'lucide-react';

import Layout from '../../components/Layout';
import MockupPreview from '../../components/merch/MockupPreview';
import type { MerchProductCard, MerchRegion, Photo } from '../../types';
import { cn, formatMoney, photoAsset } from '../../lib/utils';

interface Props {
    products: MerchProductCard[];
    photos: Photo[];
    selected_photo: Photo | null;
    region: MerchRegion;
}

const categories = [
    { value: 'all', label: 'All products' },
    { value: 'apparel', label: 'Apparel' },
    { value: 'home', label: 'Home' },
    { value: 'stationery', label: 'Stationery' },
    { value: 'accessory', label: 'Accessories' },
];

export default function MerchIndex({ products, photos, selected_photo, region }: Props) {
    const [category, setCategory] = useState('all');
    const filtered = useMemo(
        () => (category === 'all' ? products : products.filter((product) => product.category === category)),
        [category, products],
    );
    const heroPhoto = selected_photo ?? photos[0] ?? null;

    return (
        <Layout wide>
            <section className="relative overflow-hidden border-b border-line">
                <div className="absolute inset-0 bg-[radial-gradient(circle_at_top_right,rgba(242,179,75,0.18),transparent_46%),radial-gradient(circle_at_bottom_left,rgba(37,99,235,0.12),transparent_40%)]" />
                <div className="relative mx-auto grid w-full max-w-[1500px] gap-10 px-4 py-14 sm:px-6 lg:grid-cols-[1.05fr_0.95fr] lg:items-center lg:px-8 lg:py-20">
                    <div>
                        <div className="flex items-center gap-2 text-[10px] font-semibold uppercase tracking-[0.22em] text-muted">
                            <Sparkles className="size-3.5 text-accent" />
                            Naba merchandise studio
                        </div>
                        <h1 className="mt-4 max-w-2xl font-display text-5xl leading-[0.95] tracking-tight sm:text-6xl lg:text-7xl">
                            Turn a photograph into something you can hold.
                        </h1>
                        <p className="mt-5 max-w-xl text-sm leading-relaxed text-muted">
                            Choose a work from the archive, compose it on a product in the live studio, and we route the
                            print to a trusted partner. The photographer earns a royalty on every sale — ownership and
                            attribution stay intact.
                        </p>
                        <div className="mt-7 flex flex-wrap gap-2">
                            <a
                                href="#catalogue"
                                className="inline-flex h-10 items-center gap-2 rounded-full bg-ink px-5 text-sm font-semibold text-canvas transition hover:bg-accent hover:text-accent-ink"
                            >
                                Browse products
                                <ArrowRight className="size-4" />
                            </a>
                            <Link
                                href="/studio/merch"
                                className="inline-flex h-10 items-center gap-2 rounded-full border border-line bg-surface px-5 text-sm font-semibold transition hover:border-ink/30"
                            >
                                <Palette className="size-4" />
                                Licence your work
                            </Link>
                        </div>
                        <div className="mt-8 flex flex-wrap gap-x-6 gap-y-2 text-xs text-muted">
                            <span className="inline-flex items-center gap-1.5">
                                <Truck className="size-3.5" />
                                Local print partners in Dhaka
                            </span>
                            <span className="inline-flex items-center gap-1.5">
                                <Globe2 className="size-3.5" />
                                International print hubs
                            </span>
                            <span className="inline-flex items-center gap-1.5">
                                <Package className="size-3.5" />
                                Printed on demand
                            </span>
                        </div>
                    </div>

                    <div className="relative mx-auto w-full max-w-md">
                        <div className="absolute -inset-5 rounded-[2.5rem] bg-accent/15 blur-2xl" />
                        {products[0] && (
                            <div className="relative rotate-[-3deg]">
                                <MockupPreview
                                    mockup={products[0].mockup}
                                    colorHex={products[0].variants[0]?.color_hex ?? '#efe7d7'}
                                    photoUrl={heroPhoto ? photoAsset(heroPhoto, 'medium') : undefined}
                                    photoAlt={heroPhoto?.title ?? 'Product preview'}
                                    mockupImage={
                                        products[0].mockup_image_path
                                            ? `/images/${products[0].mockup_image_path}`
                                            : undefined
                                    }
                                    print={{
                                        x: products[0].print_x,
                                        y: products[0].print_y,
                                        width: products[0].print_width,
                                        height: products[0].print_height,
                                    }}
                                    transform={{ scale: 1.08, offset_x: 0.04, offset_y: -0.03, rotation: 0 }}
                                    className="aspect-square border border-line bg-surface shadow-2xl"
                                />
                            </div>
                        )}
                        <div className="absolute -bottom-4 -right-4 rounded-2xl border border-line bg-surface px-4 py-3 text-xs shadow-xl">
                            <p className="font-semibold text-ink">Artist royalty included</p>
                            <p className="mt-1 text-muted">Paid when the parcel ships</p>
                        </div>
                    </div>
                </div>
            </section>

            <div className="mx-auto w-full max-w-[1500px] px-4 py-10 sm:px-6 lg:px-8">
                <div className="flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                    <div>
                        <p className="text-[10px] font-semibold uppercase tracking-[0.22em] text-muted">Catalogue</p>
                        <h2 className="mt-2 font-display text-4xl tracking-tight">Start with a product</h2>
                    </div>
                    <div className="inline-flex rounded-full border border-line bg-surface p-1 text-xs font-semibold">
                        <Link
                            href="/merch?region=bd"
                            className={cn(
                                'rounded-full px-4 py-2 transition',
                                region === 'bd' ? 'bg-ink text-canvas' : 'text-muted hover:text-ink',
                            )}
                        >
                            Bangladesh · ৳
                        </Link>
                        <Link
                            href="/merch?region=global"
                            className={cn(
                                'rounded-full px-4 py-2 transition',
                                region === 'global' ? 'bg-ink text-canvas' : 'text-muted hover:text-ink',
                            )}
                        >
                            International · $
                        </Link>
                    </div>
                </div>

                {selected_photo && (
                    <div className="mt-5 flex items-center gap-3 rounded-2xl border border-accent/30 bg-accent/5 p-3">
                        <img
                            src={photoAsset(selected_photo, 'thumb')}
                            alt={selected_photo.title}
                            className="size-14 rounded-xl object-cover"
                        />
                        <div className="min-w-0 flex-1">
                            <p className="text-[10px] font-semibold uppercase tracking-[0.18em] text-accent">
                                Creating with this photograph
                            </p>
                            <p className="truncate text-sm font-semibold">{selected_photo.title}</p>
                            <p className="truncate text-[11px] text-muted">{selected_photo.author}</p>
                        </div>
                        <Link
                            href={`/photos/${selected_photo.slug}`}
                            className="text-[11px] font-semibold text-muted hover:text-ink"
                        >
                            View photo
                        </Link>
                    </div>
                )}

                <div id="catalogue" className="mt-6 flex flex-wrap gap-2">
                    {categories.map((item) => (
                        <button
                            key={item.value}
                            type="button"
                            onClick={() => setCategory(item.value)}
                            className={cn(
                                'rounded-full border px-4 py-2 text-xs font-semibold transition',
                                category === item.value
                                    ? 'border-ink bg-ink text-canvas'
                                    : 'border-line bg-surface text-muted hover:border-ink/30 hover:text-ink',
                            )}
                        >
                            {item.label}
                        </button>
                    ))}
                </div>

                <div className="mt-6 grid gap-5 sm:grid-cols-2 xl:grid-cols-3">
                    {filtered.map((product, index) => {
                        const photo = photos[index % Math.max(photos.length, 1)] ?? photos[0];
                        const variant = product.variants[0];

                        return (
                            <Link
                                key={product.id}
                                href={`/merch/${product.slug}?region=${region}${selected_photo ? `&photo=${selected_photo.slug}` : ''}`}
                                className="group rounded-3xl border border-line bg-surface p-3 transition hover:-translate-y-0.5 hover:border-ink/25 hover:shadow-xl"
                            >
                                <div className="relative overflow-hidden rounded-2xl bg-panel">
                                    <MockupPreview
                                        mockup={product.mockup}
                                        colorHex={variant?.color_hex ?? '#efe7d7'}
                                        photoUrl={photo ? photoAsset(photo, 'medium') : undefined}
                                        photoAlt={photo?.title ?? product.name}
                                        mockupImage={
                                            product.mockup_image_path
                                                ? `/images/${product.mockup_image_path}`
                                                : undefined
                                        }
                                        print={{
                                            x: product.print_x,
                                            y: product.print_y,
                                            width: product.print_width,
                                            height: product.print_height,
                                        }}
                                        transform={{ scale: 1.04, offset_x: 0, offset_y: 0, rotation: 0 }}
                                        className="aspect-square"
                                    />
                                    {product.featured && (
                                        <span className="absolute left-3 top-3 rounded-full bg-canvas/90 px-2.5 py-1 text-[9px] font-bold uppercase tracking-[0.16em] text-ink backdrop-blur">
                                            Studio pick
                                        </span>
                                    )}
                                </div>
                                <div className="flex items-start justify-between gap-3 px-2 pb-1 pt-4">
                                    <div>
                                        <h3 className="font-display text-2xl tracking-tight">{product.name}</h3>
                                        <p className="mt-1 line-clamp-2 text-xs leading-relaxed text-muted">
                                            {product.tagline ?? product.description}
                                        </p>
                                    </div>
                                    <div className="shrink-0 text-right">
                                        <p className="text-[10px] uppercase tracking-[0.14em] text-muted">From</p>
                                        <p className="mt-0.5 text-sm font-semibold">
                                            {formatMoney(product.from_price_cents, product.currency)}
                                        </p>
                                    </div>
                                </div>
                                <div className="mt-2 flex items-center justify-between border-t border-line/70 px-2 pt-3 text-[11px] text-muted">
                                    <span className="inline-flex items-center gap-1.5">
                                        <Wand2 className="size-3.5 text-accent" />
                                        {product.variants.length} options
                                    </span>
                                    <span className="inline-flex items-center gap-1 font-semibold text-ink transition group-hover:text-accent">
                                        Design it
                                        <ArrowRight className="size-3.5" />
                                    </span>
                                </div>
                            </Link>
                        );
                    })}
                </div>

                {filtered.length === 0 && (
                    <div className="mt-10 rounded-3xl border border-dashed border-line px-6 py-16 text-center text-sm text-muted">
                        No products in this category yet.
                    </div>
                )}
            </div>
        </Layout>
    );
}
