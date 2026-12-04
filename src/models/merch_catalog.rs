use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum MerchCategory {
    Apparel,
    Home,
    Stationery,
    Accessory,
}

impl MerchCategory {
    pub fn label(self) -> &'static str {
        match self {
            MerchCategory::Apparel => "Apparel",
            MerchCategory::Home => "Home",
            MerchCategory::Stationery => "Stationery",
            MerchCategory::Accessory => "Accessories",
        }
    }
}

/// The SVG silhouette the storefront and designer use for live previews.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum MerchMockup {
    Tshirt,
    Hoodie,
    Mug,
    Poster,
    Tote,
    Cap,
    Notebook,
}

impl MerchMockup {
    pub fn label(self) -> &'static str {
        match self {
            MerchMockup::Tshirt => "T-shirt",
            MerchMockup::Hoodie => "Hoodie",
            MerchMockup::Mug => "Mug",
            MerchMockup::Poster => "Framed poster",
            MerchMockup::Tote => "Tote bag",
            MerchMockup::Cap => "Cap",
            MerchMockup::Notebook => "Notebook",
        }
    }

    pub fn slug(self) -> &'static str {
        match self {
            MerchMockup::Tshirt => "tshirt",
            MerchMockup::Hoodie => "hoodie",
            MerchMockup::Mug => "mug",
            MerchMockup::Poster => "poster",
            MerchMockup::Tote => "tote",
            MerchMockup::Cap => "cap",
            MerchMockup::Notebook => "notebook",
        }
    }

    /// Whether the print surface needs a light background for the preview.
    pub fn is_dark_by_default(self) -> bool {
        matches!(self, MerchMockup::Poster)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum MerchRegion {
    Bd,
    Global,
}

impl MerchRegion {
    pub fn slug(self) -> &'static str {
        match self {
            MerchRegion::Bd => "bd",
            MerchRegion::Global => "global",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            MerchRegion::Bd => "Bangladesh",
            MerchRegion::Global => "International",
        }
    }

    pub fn from_slug(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "bd" | "bangladesh" => Some(MerchRegion::Bd),
            "global" | "international" | "intl" => Some(MerchRegion::Global),
            _ => None,
        }
    }

    pub fn default_currency(self) -> &'static str {
        match self {
            MerchRegion::Bd => "BDT",
            MerchRegion::Global => "USD",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum FulfillmentProvider {
    LocalVendor,
    Gelato,
    Printful,
}

impl FulfillmentProvider {
    pub fn slug(self) -> &'static str {
        match self {
            FulfillmentProvider::LocalVendor => "local_vendor",
            FulfillmentProvider::Gelato => "gelato",
            FulfillmentProvider::Printful => "printful",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            FulfillmentProvider::LocalVendor => "Local print partner",
            FulfillmentProvider::Gelato => "Gelato",
            FulfillmentProvider::Printful => "Printful",
        }
    }

    pub fn is_local(self) -> bool {
        matches!(self, FulfillmentProvider::LocalVendor)
    }

    pub fn from_slug(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "local_vendor" => Some(FulfillmentProvider::LocalVendor),
            "gelato" => Some(FulfillmentProvider::Gelato),
            "printful" => Some(FulfillmentProvider::Printful),
            _ => None,
        }
    }
}

#[model(route_key = "slug")]
pub struct MerchProduct {
    pub id: i64,
    pub slug: String,
    pub name: String,
    pub tagline: Option<String>,
    pub description: Option<String>,
    pub category: MerchCategory,
    pub mockup: MerchMockup,
    /// Print area on the mockup, in basis points of the mockup's width and height.
    pub print_x: i32,
    pub print_y: i32,
    pub print_width: i32,
    pub print_height: i32,
    /// Print area resolution at the configured DPI.
    pub print_px_width: i32,
    pub print_px_height: i32,
    pub default_royalty_percent: i32,
    pub mockup_image_path: Option<String>,
    #[default]
    pub featured: bool,
    #[default]
    pub active: bool,
    #[default]
    pub sort_order: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many(foreign_key = "product_id")]
    pub variants: HasMany<MerchVariant>,
    #[has_many(foreign_key = "product_id")]
    pub market_configs: HasMany<MerchMarketConfig>,
}

impl MerchProduct {
    pub fn print_area(&self) -> PrintArea {
        PrintArea {
            x: self.print_x,
            y: self.print_y,
            width: self.print_width,
            height: self.print_height,
            pixel_width: self.print_px_width,
            pixel_height: self.print_px_height,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrintArea {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub pixel_width: i32,
    pub pixel_height: i32,
}

#[model]
pub struct MerchVariant {
    pub id: i64,
    pub product_id: i64,
    pub sku: String,
    pub name: String,
    pub color_name: String,
    pub color_hex: String,
    pub size: Option<String>,
    #[default]
    pub price_delta_cents: i64,
    pub provider_sku: Option<String>,
    #[default]
    pub active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub product: BelongsTo<MerchProduct>,
}

#[model]
pub struct MerchMarketConfig {
    pub id: i64,
    pub product_id: i64,
    pub region: MerchRegion,
    pub currency: String,
    pub base_price_cents: i64,
    pub unit_cost_cents: i64,
    #[default]
    pub shipping_cents: i64,
    pub fulfillment_provider: FulfillmentProvider,
    pub provider_sku: Option<String>,
    #[default]
    pub estimated_days_min: i32,
    #[default]
    pub estimated_days_max: i32,
    #[default]
    pub active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub product: BelongsTo<MerchProduct>,
}

impl MerchMarketConfig {
    pub fn unit_price_cents(&self, variant: &MerchVariant) -> i64 {
        self.base_price_cents.saturating_add(variant.price_delta_cents).max(0)
    }
}

#[factory(MerchProduct)]
pub struct MerchProductFactory;

impl MerchProductFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<MerchProduct> {
        create!(MerchProduct {
            slug: format!("merch-{}", fake.slug()),
            name: fake.sentence(),
            tagline: Some("Made with a photograph from the archive.".to_owned()),
            description: Some(fake.paragraph()),
            category: MerchCategory::Apparel,
            mockup: MerchMockup::Tshirt,
            print_x: 3_000_i32,
            print_y: 2_200_i32,
            print_width: 4_000_i32,
            print_height: 4_800_i32,
            print_px_width: 2_400_i32,
            print_px_height: 2_880_i32,
            default_royalty_percent: 15_i32,
            mockup_image_path: None::<String>,
            featured: false,
            active: true,
            sort_order: 0_i32,
        })
    }
}

#[factory(MerchVariant)]
pub struct MerchVariantFactory;

impl MerchVariantFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<MerchVariant> {
        create!(MerchVariant {
            product: MerchProduct::factory(),
            sku: format!("VAR-{}", &fake.uuid().to_string()[..8]),
            name: "Natural / Medium".to_owned(),
            color_name: "Natural".to_owned(),
            color_hex: "#efe7d7",
            size: Some("M".to_owned()),
            price_delta_cents: 0_i64,
            provider_sku: None::<String>,
            active: true,
        })
    }
}

#[factory(MerchMarketConfig)]
pub struct MerchMarketConfigFactory;

impl MerchMarketConfigFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<MerchMarketConfig> {
        create!(MerchMarketConfig {
            product: MerchProduct::factory(),
            region: MerchRegion::Bd,
            currency: "BDT",
            base_price_cents: 189_000_i64,
            unit_cost_cents: 105_000_i64,
            shipping_cents: 8_000_i64,
            fulfillment_provider: FulfillmentProvider::LocalVendor,
            provider_sku: None::<String>,
            estimated_days_min: 3_i32,
            estimated_days_max: 7_i32,
            active: true,
        })
    }
}
