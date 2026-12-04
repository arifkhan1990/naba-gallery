use laravel::db;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{MerchProduct, MerchVariant, Photo, User};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, db::Json)]
pub struct DesignTransform {
    /// Multiplier applied after the image is scaled to cover the print area.
    pub scale: f64,
    /// Horizontal pan, where -1 is the leftmost crop and 1 the rightmost.
    pub offset_x: f64,
    /// Vertical pan, where -1 is the topmost crop and 1 the bottommost.
    pub offset_y: f64,
    /// Clockwise rotation in degrees.
    pub rotation: f64,
}

impl Default for DesignTransform {
    fn default() -> Self {
        DesignTransform {
            scale: 1.0,
            offset_x: 0.0,
            offset_y: 0.0,
            rotation: 0.0,
        }
    }
}

impl DesignTransform {
    pub fn clamped(self) -> Self {
        DesignTransform {
            scale: self.scale.clamp(1.0, 4.0),
            offset_x: self.offset_x.clamp(-1.0, 1.0),
            offset_y: self.offset_y.clamp(-1.0, 1.0),
            rotation: self.rotation.clamp(-180.0, 180.0),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum DesignStatus {
    Draft,
    Ordered,
    Archived,
}

#[model(route_key = "public_id")]
pub struct MerchDesign {
    pub id: i64,
    pub public_id: String,
    pub user_id: i64,
    pub photo_id: i64,
    pub product_id: i64,
    pub variant_id: i64,
    #[default]
    pub placement: String,
    pub transform: DesignTransform,
    #[default]
    pub background_hex: String,
    pub preview_path: Option<String>,
    #[serde(skip)]
    pub print_file_path: Option<String>,
    #[default]
    pub status: DesignStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub photo: BelongsTo<Photo>,
    #[belongs_to]
    pub product: BelongsTo<MerchProduct>,
    #[belongs_to]
    pub variant: BelongsTo<MerchVariant>,
}

#[factory(MerchDesign)]
pub struct MerchDesignFactory;

impl MerchDesignFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<MerchDesign> {
        create!(MerchDesign {
            public_id: format!("dsg_{}", fake.uuid().to_string().replace('-', "")),
            user: User::factory(),
            photo: Photo::factory(),
            product: MerchProduct::factory(),
            variant: MerchVariant::factory(),
            placement: "front".to_owned(),
            transform: DesignTransform::default(),
            background_hex: "#ffffff".to_owned(),
            preview_path: None::<String>,
            print_file_path: None::<String>,
            status: DesignStatus::Draft,
        })
    }
}
