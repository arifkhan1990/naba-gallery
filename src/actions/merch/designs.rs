use crate::config::Merch;
use crate::models::{DesignStatus, DesignTransform, MerchDesign, MerchProduct, MerchVariant, Photo};
use crate::services::merch_images::{self, Composition};
use crate::services::storage as gallery_storage;
use laravel::model::{create, update};

pub struct NewDesign {
    pub user_id: i64,
    pub photo_id: i64,
    pub product_id: i64,
    pub variant_id: i64,
    pub transform: DesignTransform,
    pub background_hex: String,
}

pub async fn create(payload: NewDesign) -> laravel::Result<MerchDesign> {
    let photo = Photo::find_or_fail(payload.photo_id).await?;
    let product = MerchProduct::find_or_fail(payload.product_id).await?;
    let variant = MerchVariant::find_or_fail(payload.variant_id).await?;

    crate::actions::merch::pricing::ensure_available(&photo, &product, &variant, 1)?;

    let public_id = format!("dsg_{}", laravel::str::random(24));
    let print_path = format!("merch/prints/{public_id}.png");
    let preview_path = format!("merch/previews/{public_id}.jpg");
    let background = parse_hex(&payload.background_hex)
        .ok_or_else(|| invalid("background_hex", "Choose a valid preview colour."))?;
    let transform = payload.transform.clamped();
    let source = merch_images::load_source(&photo).await?;
    let composition = Composition::print(product.print_px_width, product.print_px_height);
    let print_bytes = merch_images::compose(&source, &composition, transform)?;
    let preview = Composition::preview(720, 720, background);
    let preview_bytes = merch_images::preview(&source, &preview, transform)?;

    let config = laravel::config();
    let merch = config.section::<Merch>();
    laravel::storage::disk(&merch.print_disk)?
        .put(&print_path, print_bytes.as_slice())
        .await?;
    gallery_storage::disk()?
        .put(&preview_path, preview_bytes.as_slice())
        .await?;

    let design = create!(MerchDesign {
        public_id,
        user_id: payload.user_id,
        photo_id: photo.id,
        product_id: product.id,
        variant_id: variant.id,
        placement: "front",
        transform,
        background_hex: payload.background_hex,
        preview_path: Some(preview_path),
        print_file_path: Some(print_path),
        status: DesignStatus::Draft,
    })
    .await?;

    Ok(design)
}

/// Re-renders a design after its photograph or transform changes, keeping the
/// same public id so checkout links stay valid.
pub async fn regenerate(design: &mut MerchDesign) -> laravel::Result<()> {
    let photo = Photo::find_or_fail(design.photo_id).await?;
    let product = MerchProduct::find_or_fail(design.product_id).await?;
    let source = merch_images::load_source(&photo).await?;
    let print_path = design
        .print_file_path
        .clone()
        .unwrap_or_else(|| format!("merch/prints/{}.png", design.public_id));
    let preview_path = design
        .preview_path
        .clone()
        .unwrap_or_else(|| format!("merch/previews/{}.jpg", design.public_id));
    let background = parse_hex(&design.background_hex).unwrap_or([255, 255, 255]);
    let composition = Composition::print(product.print_px_width, product.print_px_height);
    let print_bytes = merch_images::compose(&source, &composition, design.transform)?;
    let preview = Composition::preview(720, 720, background);
    let preview_bytes = merch_images::preview(&source, &preview, design.transform)?;
    let config = laravel::config();
    let merch = config.section::<Merch>();

    laravel::storage::disk(&merch.print_disk)?
        .put(&print_path, print_bytes.as_slice())
        .await?;
    gallery_storage::disk()?
        .put(&preview_path, preview_bytes.as_slice())
        .await?;

    update!(design {
        print_file_path: Some(print_path),
        preview_path: Some(preview_path),
    })
    .await?;

    Ok(())
}

pub async fn load_print_file(design: &MerchDesign) -> laravel::Result<Vec<u8>> {
    let path = design
        .print_file_path
        .as_deref()
        .ok_or_else(|| laravel::Error::msg("this design has no print file yet"))?;
    let config = laravel::config();
    let merch = config.section::<Merch>();

    Ok(laravel::storage::disk(&merch.print_disk)?
        .get_with_limit(path, 64 * 1024 * 1024)
        .await?
        .to_vec())
}

pub fn preview_url(design: &MerchDesign) -> Option<String> {
    design.preview_path.as_deref().map(|path| format!("/images/{path}"))
}

pub fn parse_hex(value: &str) -> Option<[u8; 3]> {
    let hex = value.trim().trim_start_matches('#');

    if hex.len() != 6 {
        return None;
    }

    let red = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let green = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let blue = u8::from_str_radix(&hex[4..6], 16).ok()?;

    Some([red, green, blue])
}

fn invalid(field: &str, message: impl Into<String>) -> laravel::Error {
    laravel::validation::InvalidInput::new().with(field, message).into()
}
