use laravel::model::create;

use crate::models::{
    FulfillmentProvider, MerchCategory, MerchMarketConfig, MerchMockup, MerchProduct, MerchRegion, MerchVariant,
    MerchVendor,
};

struct VariantSeed {
    sku: &'static str,
    name: &'static str,
    color_name: &'static str,
    color_hex: &'static str,
    size: Option<&'static str>,
    delta_cents: i64,
}

struct ProductSeed {
    slug: &'static str,
    name: &'static str,
    tagline: &'static str,
    description: &'static str,
    category: MerchCategory,
    mockup: MerchMockup,
    print: (i32, i32, i32, i32),
    print_px: (i32, i32),
    featured: bool,
    sort_order: i32,
    bd: (i64, i64, i64),
    global: (i64, i64, i64),
    variants: &'static [VariantSeed],
}

const PRODUCTS: &[ProductSeed] = &[
    ProductSeed {
        slug: "classic-cotton-tee",
        name: "Classic cotton tee",
        tagline: "Combed cotton, relaxed fit, print on the chest.",
        description: "A midweight 180 GSM combed cotton tee with a soft hand feel and a clean chest print area. Printed and finished by a local partner in Dhaka or an international print hub for overseas orders.",
        category: MerchCategory::Apparel,
        mockup: MerchMockup::Tshirt,
        print: (3_000, 2_300, 4_000, 4_600),
        print_px: (2_400, 2_760),
        featured: true,
        sort_order: 1,
        bd: (189_000, 105_000, 8_000),
        global: (2_900, 1_600, 700),
        variants: &[
            VariantSeed {
                sku: "tee-natural-s",
                name: "Natural / S",
                color_name: "Natural",
                color_hex: "#efe7d7",
                size: Some("S"),
                delta_cents: 0,
            },
            VariantSeed {
                sku: "tee-natural-m",
                name: "Natural / M",
                color_name: "Natural",
                color_hex: "#efe7d7",
                size: Some("M"),
                delta_cents: 0,
            },
            VariantSeed {
                sku: "tee-natural-l",
                name: "Natural / L",
                color_name: "Natural",
                color_hex: "#efe7d7",
                size: Some("L"),
                delta_cents: 0,
            },
            VariantSeed {
                sku: "tee-natural-xl",
                name: "Natural / XL",
                color_name: "Natural",
                color_hex: "#efe7d7",
                size: Some("XL"),
                delta_cents: 5_000,
            },
            VariantSeed {
                sku: "tee-black-s",
                name: "Ink black / S",
                color_name: "Ink black",
                color_hex: "#161616",
                size: Some("S"),
                delta_cents: 0,
            },
            VariantSeed {
                sku: "tee-black-m",
                name: "Ink black / M",
                color_name: "Ink black",
                color_hex: "#161616",
                size: Some("M"),
                delta_cents: 0,
            },
            VariantSeed {
                sku: "tee-black-l",
                name: "Ink black / L",
                color_name: "Ink black",
                color_hex: "#161616",
                size: Some("L"),
                delta_cents: 0,
            },
            VariantSeed {
                sku: "tee-black-xl",
                name: "Ink black / XL",
                color_name: "Ink black",
                color_hex: "#161616",
                size: Some("XL"),
                delta_cents: 5_000,
            },
            VariantSeed {
                sku: "tee-white-s",
                name: "Gallery white / S",
                color_name: "Gallery white",
                color_hex: "#f7f7f4",
                size: Some("S"),
                delta_cents: 0,
            },
            VariantSeed {
                sku: "tee-white-m",
                name: "Gallery white / M",
                color_name: "Gallery white",
                color_hex: "#f7f7f4",
                size: Some("M"),
                delta_cents: 0,
            },
            VariantSeed {
                sku: "tee-white-l",
                name: "Gallery white / L",
                color_name: "Gallery white",
                color_hex: "#f7f7f4",
                size: Some("L"),
                delta_cents: 0,
            },
            VariantSeed {
                sku: "tee-white-xl",
                name: "Gallery white / XL",
                color_name: "Gallery white",
                color_hex: "#f7f7f4",
                size: Some("XL"),
                delta_cents: 5_000,
            },
        ],
    },
    ProductSeed {
        slug: "heavyweight-hoodie",
        name: "Heavyweight hoodie",
        tagline: "Brushed fleece, dropped shoulder, gallery-grade print.",
        description: "A 400 GSM brushed fleece hoodie with a roomy body and a large chest print. The heavyweight fabric holds fine art reproductions without losing detail.",
        category: MerchCategory::Apparel,
        mockup: MerchMockup::Hoodie,
        print: (3_200, 2_600, 3_600, 3_800),
        print_px: (2_400, 2_530),
        featured: true,
        sort_order: 2,
        bd: (349_000, 230_000, 10_000),
        global: (4_900, 2_900, 900),
        variants: &[
            VariantSeed {
                sku: "hoodie-black-m",
                name: "Ink black / M",
                color_name: "Ink black",
                color_hex: "#161616",
                size: Some("M"),
                delta_cents: 0,
            },
            VariantSeed {
                sku: "hoodie-black-l",
                name: "Ink black / L",
                color_name: "Ink black",
                color_hex: "#161616",
                size: Some("L"),
                delta_cents: 0,
            },
            VariantSeed {
                sku: "hoodie-black-xl",
                name: "Ink black / XL",
                color_name: "Ink black",
                color_hex: "#161616",
                size: Some("XL"),
                delta_cents: 7_000,
            },
            VariantSeed {
                sku: "hoodie-charcoal-m",
                name: "Charcoal / M",
                color_name: "Charcoal",
                color_hex: "#4a4744",
                size: Some("M"),
                delta_cents: 0,
            },
            VariantSeed {
                sku: "hoodie-charcoal-l",
                name: "Charcoal / L",
                color_name: "Charcoal",
                color_hex: "#4a4744",
                size: Some("L"),
                delta_cents: 0,
            },
            VariantSeed {
                sku: "hoodie-charcoal-xl",
                name: "Charcoal / XL",
                color_name: "Charcoal",
                color_hex: "#4a4744",
                size: Some("XL"),
                delta_cents: 7_000,
            },
            VariantSeed {
                sku: "hoodie-natural-m",
                name: "Natural / M",
                color_name: "Natural",
                color_hex: "#e6dccb",
                size: Some("M"),
                delta_cents: 0,
            },
            VariantSeed {
                sku: "hoodie-natural-l",
                name: "Natural / L",
                color_name: "Natural",
                color_hex: "#e6dccb",
                size: Some("L"),
                delta_cents: 0,
            },
            VariantSeed {
                sku: "hoodie-natural-xl",
                name: "Natural / XL",
                color_name: "Natural",
                color_hex: "#e6dccb",
                size: Some("XL"),
                delta_cents: 7_000,
            },
        ],
    },
    ProductSeed {
        slug: "art-mug",
        name: "Art mug",
        tagline: "11oz ceramic mug with a wrap-around print.",
        description: "A glossy 11oz ceramic mug with a dye-sublimation print that wraps across the body. Dishwasher safe and packed in a rigid gift box.",
        category: MerchCategory::Home,
        mockup: MerchMockup::Mug,
        print: (2_000, 2_200, 5_500, 4_200),
        print_px: (2_400, 1_830),
        featured: true,
        sort_order: 3,
        bd: (99_000, 55_000, 6_000),
        global: (1_900, 900, 800),
        variants: &[
            VariantSeed {
                sku: "mug-white",
                name: "White / 11oz",
                color_name: "White",
                color_hex: "#f7f7f4",
                size: None,
                delta_cents: 0,
            },
            VariantSeed {
                sku: "mug-black",
                name: "Black / 11oz",
                color_name: "Black",
                color_hex: "#1a1a1a",
                size: None,
                delta_cents: 0,
            },
        ],
    },
    ProductSeed {
        slug: "framed-art-print",
        name: "Framed art print",
        tagline: "A3 archival print in a solid wood frame.",
        description: "A museum-grade 250 GSM archival print on textured matte paper, mounted in a solid wood frame with a 5cm mat. The highest-margin way to sell a photograph.",
        category: MerchCategory::Home,
        mockup: MerchMockup::Poster,
        print: (1_800, 1_800, 6_400, 6_400),
        print_px: (2_400, 2_400),
        featured: true,
        sort_order: 4,
        bd: (249_000, 150_000, 10_000),
        global: (3_900, 1_900, 1_200),
        variants: &[
            VariantSeed {
                sku: "poster-natural",
                name: "Natural oak / A3",
                color_name: "Natural oak",
                color_hex: "#c8a97a",
                size: Some("A3"),
                delta_cents: 0,
            },
            VariantSeed {
                sku: "poster-black",
                name: "Ink black / A3",
                color_name: "Ink black",
                color_hex: "#1a1a1a",
                size: Some("A3"),
                delta_cents: 0,
            },
        ],
    },
    ProductSeed {
        slug: "gallery-tote",
        name: "Gallery tote",
        tagline: "Heavy canvas, reinforced handles, one big print.",
        description: "A 12oz natural canvas tote with reinforced handles and a full-width print. Designed for gallery shops and book fairs.",
        category: MerchCategory::Accessory,
        mockup: MerchMockup::Tote,
        print: (2_000, 3_000, 6_000, 5_000),
        print_px: (2_400, 2_000),
        featured: false,
        sort_order: 5,
        bd: (129_000, 70_000, 7_000),
        global: (2_400, 1_100, 600),
        variants: &[VariantSeed {
            sku: "tote-natural",
            name: "Natural canvas",
            color_name: "Natural",
            color_hex: "#e6dccb",
            size: None,
            delta_cents: 0,
        }],
    },
    ProductSeed {
        slug: "hardcover-notebook",
        name: "Hardcover notebook",
        tagline: "A5 linen hardcover with a wrap-around cover.",
        description: "An A5 linen-bound notebook with 160 pages of 100 GSM ivory paper and a full-bleed cover print. A low-cost gift that ships well.",
        category: MerchCategory::Stationery,
        mockup: MerchMockup::Notebook,
        print: (1_000, 1_000, 8_000, 8_000),
        print_px: (2_000, 2_000),
        featured: false,
        sort_order: 6,
        bd: (119_000, 65_000, 6_000),
        global: (2_200, 1_100, 600),
        variants: &[
            VariantSeed {
                sku: "notebook-black",
                name: "Ink black / A5",
                color_name: "Ink black",
                color_hex: "#1a1a1a",
                size: Some("A5"),
                delta_cents: 0,
            },
            VariantSeed {
                sku: "notebook-natural",
                name: "Natural linen / A5",
                color_name: "Natural linen",
                color_hex: "#d9cbb5",
                size: Some("A5"),
                delta_cents: 0,
            },
        ],
    },
];

pub async fn seed() -> laravel::Result<usize> {
    let mut created = 0;

    for seed in PRODUCTS {
        let product = match MerchProduct::query()
            .filter(MerchProduct::slug.eq(seed.slug))
            .first()
            .await?
        {
            Some(product) => product,
            None => {
                created += 1;

                create!(MerchProduct {
                    slug: seed.slug,
                    name: seed.name,
                    tagline: Some(seed.tagline.to_owned()),
                    description: Some(seed.description.to_owned()),
                    category: seed.category,
                    mockup: seed.mockup,
                    print_x: seed.print.0,
                    print_y: seed.print.1,
                    print_width: seed.print.2,
                    print_height: seed.print.3,
                    print_px_width: seed.print_px.0,
                    print_px_height: seed.print_px.1,
                    default_royalty_percent: 15_i32,
                    featured: seed.featured,
                    active: true,
                    sort_order: seed.sort_order,
                })
                .await?
            }
        };

        ensure_market(
            product.id,
            MerchRegion::Bd,
            seed.bd,
            "BDT",
            FulfillmentProvider::LocalVendor,
        )
        .await?;
        ensure_market(
            product.id,
            MerchRegion::Global,
            seed.global,
            "USD",
            FulfillmentProvider::Gelato,
        )
        .await?;

        for variant in seed.variants {
            if MerchVariant::query()
                .filter(MerchVariant::product_id.eq(product.id) & MerchVariant::sku.eq(variant.sku))
                .exists()
                .await?
            {
                continue;
            }

            create!(MerchVariant {
                product_id: product.id,
                sku: variant.sku,
                name: variant.name,
                color_name: variant.color_name,
                color_hex: variant.color_hex,
                size: variant.size.map(str::to_owned),
                price_delta_cents: variant.delta_cents,
                provider_sku: None::<String>,
                active: true,
            })
            .await?;
        }
    }

    if !MerchVendor::query()
        .filter(MerchVendor::slug.eq("naba-press-dhaka"))
        .exists()
        .await?
    {
        create!(MerchVendor {
            user_id: None::<i64>,
            name: "Naba Press Dhaka",
            slug: "naba-press-dhaka",
            email: Some("press@naba.gallery".to_owned()),
            phone: Some("+8801700000000".to_owned()),
            city: Some("Dhaka".to_owned()),
            capabilities: serde_json::json!(["all"]),
            active: true,
        })
        .await?;
    }

    Ok(created)
}

async fn ensure_market(
    product_id: i64,
    region: MerchRegion,
    pricing: (i64, i64, i64),
    currency: &str,
    provider: FulfillmentProvider,
) -> laravel::Result<()> {
    if MerchMarketConfig::query()
        .filter(MerchMarketConfig::product_id.eq(product_id) & MerchMarketConfig::region.eq(region))
        .exists()
        .await?
    {
        return Ok(());
    }

    create!(MerchMarketConfig {
        product_id,
        region,
        currency,
        base_price_cents: pricing.0,
        unit_cost_cents: pricing.1,
        shipping_cents: pricing.2,
        fulfillment_provider: provider,
        provider_sku: None::<String>,
        estimated_days_min: if region == MerchRegion::Bd { 3 } else { 7 },
        estimated_days_max: if region == MerchRegion::Bd { 7 } else { 14 },
        active: true,
    })
    .await?;

    Ok(())
}
