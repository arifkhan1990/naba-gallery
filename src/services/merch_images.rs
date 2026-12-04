use std::io::Cursor;

use image::imageops::FilterType;
use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};

use crate::models::{DesignTransform, Photo};
use crate::services::storage as gallery_storage;

const SOURCE_LIMIT: usize = 64 * 1024 * 1024;

pub struct Composition {
    pub width: u32,
    pub height: u32,
    pub background: Option<[u8; 3]>,
}

impl Composition {
    pub fn print(width: i32, height: i32) -> Self {
        Composition {
            width: width.max(64) as u32,
            height: height.max(64) as u32,
            background: None,
        }
    }

    pub fn preview(width: u32, height: u32, background: [u8; 3]) -> Self {
        Composition {
            width: width.max(64),
            height: height.max(64),
            background: Some(background),
        }
    }
}

pub async fn load_source(photo: &Photo) -> laravel::Result<Vec<u8>> {
    let original_path = format!("{}/original.{}", photo.storage_path, photo.original_extension);
    let originals = gallery_storage::originals_disk()?;

    if originals.exists(&original_path).await? {
        return Ok(originals
            .get_with_limit(&original_path, SOURCE_LIMIT as u64)
            .await?
            .to_vec());
    }

    let disk = gallery_storage::disk()?;

    for name in ["large.jpg", "medium.jpg", "thumb.jpg"] {
        let path = format!("{}/{name}", photo.storage_path);

        if disk.exists(&path).await? {
            return Ok(disk.get_with_limit(&path, SOURCE_LIMIT as u64).await?.to_vec());
        }
    }

    Err(laravel::Error::msg("the photograph's source file is not available"))
}

/// Renders the print area. With no background the result keeps transparent
/// pixels so the garment colour shows through; a preview fills the canvas.
pub fn compose(bytes: &[u8], composition: &Composition, transform: DesignTransform) -> laravel::Result<Vec<u8>> {
    let source = image::load_from_memory(bytes)
        .map_err(|error| laravel::Error::msg(format!("the photograph could not be read: {error}")))?
        .to_rgba8();
    let canvas = render(&source, composition, transform.clamped());

    let mut output = Cursor::new(Vec::new());
    DynamicImage::ImageRgba8(canvas)
        .write_to(&mut output, ImageFormat::Png)
        .map_err(|error| laravel::Error::msg(format!("the print file could not be encoded: {error}")))?;

    Ok(output.into_inner())
}

/// Renders a compact opaque preview for order cards and storefront thumbnails.
pub fn preview(bytes: &[u8], composition: &Composition, transform: DesignTransform) -> laravel::Result<Vec<u8>> {
    let source = image::load_from_memory(bytes)
        .map_err(|error| laravel::Error::msg(format!("the photograph could not be read: {error}")))?
        .to_rgba8();
    let canvas = render(&source, composition, transform.clamped());
    let mut output = Cursor::new(Vec::new());

    DynamicImage::ImageRgba8(canvas)
        .to_rgb8()
        .write_to(&mut output, ImageFormat::Jpeg)
        .map_err(|error| laravel::Error::msg(format!("the preview could not be encoded: {error}")))?;

    Ok(output.into_inner())
}

fn render(source: &RgbaImage, composition: &Composition, transform: DesignTransform) -> RgbaImage {
    let width = composition.width;
    let height = composition.height;
    let radians = transform.rotation.to_radians();
    let sin = radians.sin();
    let cos = radians.cos();
    let source_width = source.width() as f64;
    let source_height = source.height() as f64;
    let canvas_width = width as f64;
    let canvas_height = height as f64;

    // Cover the canvas even after rotation, so no transparent wedge appears.
    let rotated_width = canvas_width * cos.abs() + canvas_height * sin.abs();
    let rotated_height = canvas_width * sin.abs() + canvas_height * cos.abs();
    let cover = (rotated_width / source_width).max(rotated_height / source_height);
    let scale = cover * transform.scale;

    let image_width = source_width * scale;
    let image_height = source_height * scale;
    let overflow_x = ((image_width - canvas_width) / 2.0).max(0.0);
    let overflow_y = ((image_height - canvas_height) / 2.0).max(0.0);
    let offset_x = transform.offset_x * overflow_x;
    let offset_y = transform.offset_y * overflow_y;

    let background = composition.background.map(|[r, g, b]| Rgba([r, g, b, 255]));
    let mut canvas = RgbaImage::from_pixel(width, height, background.unwrap_or(Rgba([0, 0, 0, 0])));
    let center_x = canvas_width / 2.0;
    let center_y = canvas_height / 2.0;

    for y in 0..height {
        for x in 0..width {
            let dx = x as f64 + 0.5 - center_x - offset_x;
            let dy = y as f64 + 0.5 - center_y - offset_y;
            let rotated_x = dx * cos + dy * sin;
            let rotated_y = -dx * sin + dy * cos;
            let source_x = rotated_x / scale + source_width / 2.0;
            let source_y = rotated_y / scale + source_height / 2.0;

            if source_x < 0.0 || source_y < 0.0 || source_x >= source_width || source_y >= source_height {
                continue;
            }

            let pixel = sample(source, source_x, source_y);

            canvas.put_pixel(x, y, blend(pixel, background));
        }
    }

    // Preview images are opaque; print files keep the alpha channel.
    if let Some(background) = background {
        for pixel in canvas.pixels_mut() {
            *pixel = blend(*pixel, Some(background));
        }
    }

    canvas
}

fn sample(source: &RgbaImage, x: f64, y: f64) -> Rgba<u8> {
    let x0 = x.floor() as u32;
    let y0 = y.floor() as u32;
    let x1 = (x0 + 1).min(source.width() - 1);
    let y1 = (y0 + 1).min(source.height() - 1);
    let fx = x - x0 as f64;
    let fy = y - y0 as f64;

    let p00 = source.get_pixel(x0, y0);
    let p10 = source.get_pixel(x1, y0);
    let p01 = source.get_pixel(x0, y1);
    let p11 = source.get_pixel(x1, y1);

    let channel = |index: usize| {
        let top = p00[index] as f64 * (1.0 - fx) + p10[index] as f64 * fx;
        let bottom = p01[index] as f64 * (1.0 - fx) + p11[index] as f64 * fx;
        (top * (1.0 - fy) + bottom * fy).round().clamp(0.0, 255.0) as u8
    };

    Rgba([channel(0), channel(1), channel(2), channel(3)])
}

fn blend(pixel: Rgba<u8>, background: Option<Rgba<u8>>) -> Rgba<u8> {
    let Some(background) = background else {
        return pixel;
    };

    let alpha = pixel[3] as f32 / 255.0;

    if alpha >= 0.999 {
        return pixel;
    }

    let mix = |front: u8, back: u8| (front as f32 * alpha + back as f32 * (1.0 - alpha)).round() as u8;

    Rgba([
        mix(pixel[0], background[0]),
        mix(pixel[1], background[1]),
        mix(pixel[2], background[2]),
        255,
    ])
}

/// Downscales a generated print file for fast storefront previews.
pub fn resize_png(bytes: &[u8], maximum_width: u32) -> laravel::Result<Vec<u8>> {
    let image = image::load_from_memory(bytes)
        .map_err(|error| laravel::Error::msg(format!("the print file could not be read: {error}")))?;
    let resized = if image.width() > maximum_width {
        image.resize(maximum_width, u32::MAX, FilterType::Lanczos3)
    } else {
        image
    };
    let mut output = Cursor::new(Vec::new());

    resized
        .to_rgba8()
        .write_to(&mut output, ImageFormat::Png)
        .map_err(|error| laravel::Error::msg(format!("the resized image could not be encoded: {error}")))?;

    Ok(output.into_inner())
}
