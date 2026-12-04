use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};

use crate::actions::merch::designs::{self, NewDesign};
use crate::models::{DesignTransform, User};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreDesign {
    #[validate(required, min_value(1))]
    pub product_id: i64,
    #[validate(required, min_value(1))]
    pub variant_id: i64,
    #[validate(required, min_value(1))]
    pub photo_id: i64,
    pub scale: Option<f64>,
    pub offset_x: Option<f64>,
    pub offset_y: Option<f64>,
    pub rotation: Option<f64>,
    #[validate(max_length(7))]
    pub background_hex: Option<String>,
}

pub async fn store(user: Authenticated<User>, Valid(input): Valid<StoreDesign>) -> laravel::Result<Redirect> {
    rate_limit::attempt(&format!("merch:design:{}", user.id), Limit::per_hour(40)).await??;

    let design = designs::create(NewDesign {
        user_id: user.id,
        photo_id: input.photo_id,
        product_id: input.product_id,
        variant_id: input.variant_id,
        transform: DesignTransform {
            scale: input.scale.unwrap_or(1.0),
            offset_x: input.offset_x.unwrap_or(0.0),
            offset_y: input.offset_y.unwrap_or(0.0),
            rotation: input.rotation.unwrap_or(0.0),
        },
        background_hex: input.background_hex.unwrap_or_else(|| "#ffffff".to_owned()),
    })
    .await?;

    Ok(Redirect::to(format!("/merch/checkout/{}", design.public_id)))
}
