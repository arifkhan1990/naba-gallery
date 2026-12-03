use std::io::Cursor;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, ImageFormat, ImageReader};
use sha2::{Digest, Sha256};
use webp::Encoder;

use crate::models::{ColorFamily, Orientation};

const THUMB_WIDTH: u32 = 720;
const THUMB_MID_WIDTH: u32 = 480;
const THUMB_SMALL_WIDTH: u32 = 360;
const MEDIUM_WIDTH: u32 = 1400;
const MEDIUM_SMALL_WIDTH: u32 = 720;
const LARGE_WIDTH: u32 = 2400;
const LARGE_SMALL_WIDTH: u32 = 1600;

const JPEG_THUMB_QUALITY: u8 = 84;
const JPEG_MEDIUM_QUALITY: u8 = 82;
const JPEG_LARGE_QUALITY: u8 = 80;

pub struct ProcessedFile {
    pub name: String,
    pub bytes: Vec<u8>,
}

pub struct ProcessedImage {
    pub original_extension: String,
    pub width: i32,
    pub height: i32,
    pub orientation: Orientation,
    pub color: ColorFamily,
    pub dominant_color: String,
    pub placeholder: String,
    pub files: Vec<ProcessedFile>,
}

pub fn checksum(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);

    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn process(bytes: &[u8]) -> laravel::Result<ProcessedImage> {
    let format =
        image::guess_format(bytes).map_err(|error| laravel::Error::msg(format!("not a supported image: {error}")))?;
    let original_extension = extension_for(format);

    let reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|error| laravel::Error::msg(format!("the image header is invalid: {error}")))?;
    let (width, height) = reader
        .into_dimensions()
        .map_err(|error| laravel::Error::msg(format!("the image dimensions could not be read: {error}")))?;

    if u64::from(width) * u64::from(height) > 80_000_000 {
        return Err(laravel::Error::msg("the image is larger than 80 megapixels"));
    }

    let image = image::load_from_memory(bytes)
        .map_err(|error| laravel::Error::msg(format!("the image could not be decoded: {error}")))?;

    let width = image.width() as i32;
    let height = image.height() as i32;
    let thumb = fit_width(&image, THUMB_WIDTH);
    let medium = fit_width(&image, MEDIUM_WIDTH);
    let large = fit_width(&image, LARGE_WIDTH);

    let mut files = vec![
        jpeg_file("thumb.jpg", &thumb, JPEG_THUMB_QUALITY)?,
        jpeg_file("medium.jpg", &medium, JPEG_MEDIUM_QUALITY)?,
        jpeg_file("large.jpg", &large, JPEG_LARGE_QUALITY)?,
    ];
    files.extend(webp_files(&thumb, &medium, &large)?);

    let (dominant_color, color) = dominant_color(&image)?;
    let placeholder = placeholder(&image)?;

    Ok(ProcessedImage {
        original_extension,
        width,
        height,
        orientation: crate::models::orientation_for(width, height),
        color,
        dominant_color,
        placeholder,
        files,
    })
}

pub fn webp_files(
    thumb: &DynamicImage,
    medium: &DynamicImage,
    large: &DynamicImage,
) -> laravel::Result<Vec<ProcessedFile>> {
    Ok(vec![
        webp_file(
            "thumb-360.webp",
            &fit_width_with(thumb, THUMB_SMALL_WIDTH, FilterType::Triangle),
            72.0,
        )?,
        thumb_mid_file(thumb)?,
        webp_file("thumb-720.webp", thumb, 74.0)?,
        webp_file(
            "medium-720.webp",
            &fit_width_with(medium, MEDIUM_SMALL_WIDTH, FilterType::Triangle),
            72.0,
        )?,
        webp_file("medium-1400.webp", medium, 74.0)?,
        webp_file(
            "large-1600.webp",
            &fit_width_with(large, LARGE_SMALL_WIDTH, FilterType::Triangle),
            72.0,
        )?,
        webp_file("large-2400.webp", large, 72.0)?,
    ])
}

pub fn thumb_mid_file(thumb: &DynamicImage) -> laravel::Result<ProcessedFile> {
    webp_file(
        "thumb-480.webp",
        &fit_width_with(thumb, THUMB_MID_WIDTH, FilterType::Triangle),
        73.0,
    )
}

pub fn public_files() -> [&'static str; 10] {
    [
        "thumb.jpg",
        "thumb-360.webp",
        "thumb-480.webp",
        "thumb-720.webp",
        "medium.jpg",
        "medium-720.webp",
        "medium-1400.webp",
        "large.jpg",
        "large-1600.webp",
        "large-2400.webp",
    ]
}

fn extension_for(format: ImageFormat) -> String {
    match format {
        ImageFormat::Jpeg => "jpg",
        ImageFormat::Png => "png",
        ImageFormat::WebP => "webp",
        ImageFormat::Gif => "gif",
        _ => "jpg",
    }
    .to_owned()
}

fn fit_width(image: &DynamicImage, maximum_width: u32) -> DynamicImage {
    fit_width_with(image, maximum_width, FilterType::Lanczos3)
}

fn fit_width_with(image: &DynamicImage, maximum_width: u32, filter: FilterType) -> DynamicImage {
    if image.width() > maximum_width {
        image.resize(maximum_width, u32::MAX, filter)
    } else {
        image.clone()
    }
}

fn jpeg_file(name: &str, image: &DynamicImage, quality: u8) -> laravel::Result<ProcessedFile> {
    Ok(ProcessedFile {
        name: name.to_owned(),
        bytes: encode_jpeg(image, quality)?,
    })
}

fn webp_file(name: &str, image: &DynamicImage, quality: f32) -> laravel::Result<ProcessedFile> {
    Ok(ProcessedFile {
        name: name.to_owned(),
        bytes: encode_webp(image, quality)?,
    })
}

fn encode_jpeg(image: &DynamicImage, quality: u8) -> laravel::Result<Vec<u8>> {
    let rgb = image.to_rgb8();
    let mut output = Vec::new();
    let mut encoder = JpegEncoder::new_with_quality(Cursor::new(&mut output), quality);

    encoder
        .encode_image(&rgb)
        .map_err(|error| laravel::Error::msg(format!("the image could not be encoded: {error}")))?;

    Ok(output)
}

fn encode_webp(image: &DynamicImage, quality: f32) -> laravel::Result<Vec<u8>> {
    let rgb = image.to_rgb8();
    let encoder = Encoder::from_rgb(rgb.as_raw(), rgb.width(), rgb.height());

    Ok(encoder.encode(quality).to_vec())
}

fn dominant_color(image: &DynamicImage) -> laravel::Result<(String, ColorFamily)> {
    let sample = image.resize(24, 24, FilterType::Nearest).to_rgb8();
    let mut totals = [0_u64; 3];
    let pixels = sample.pixels().count().max(1) as u64;

    for pixel in sample.pixels() {
        totals[0] += u64::from(pixel[0]);
        totals[1] += u64::from(pixel[1]);
        totals[2] += u64::from(pixel[2]);
    }

    let red = (totals[0] / pixels) as u8;
    let green = (totals[1] / pixels) as u8;
    let blue = (totals[2] / pixels) as u8;

    Ok((
        format!("#{red:02x}{green:02x}{blue:02x}"),
        color_family(red, green, blue),
    ))
}

fn placeholder(image: &DynamicImage) -> laravel::Result<String> {
    let bytes = encode_jpeg(&fit_width(image, 24), 38)?;

    Ok(format!("data:image/jpeg;base64,{}", STANDARD.encode(bytes)))
}

fn color_family(red: u8, green: u8, blue: u8) -> ColorFamily {
    let (hue, saturation, lightness) = hsl(red, green, blue);

    if saturation < 0.14 || lightness < 0.10 || lightness > 0.92 {
        return ColorFamily::Neutral;
    }

    match hue {
        h if !(15.0..345.0).contains(&h) => ColorFamily::Red,
        h if h < 45.0 => ColorFamily::Orange,
        h if h < 70.0 => ColorFamily::Yellow,
        h if h < 165.0 => ColorFamily::Green,
        h if h < 200.0 => ColorFamily::Teal,
        h if h < 255.0 => ColorFamily::Blue,
        h if h < 290.0 => ColorFamily::Purple,
        _ => ColorFamily::Pink,
    }
}

fn hsl(red: u8, green: u8, blue: u8) -> (f32, f32, f32) {
    let red = f32::from(red) / 255.0;
    let green = f32::from(green) / 255.0;
    let blue = f32::from(blue) / 255.0;
    let maximum = red.max(green).max(blue);
    let minimum = red.min(green).min(blue);
    let delta = maximum - minimum;
    let lightness = (maximum + minimum) / 2.0;

    if delta == 0.0 {
        return (0.0, 0.0, lightness);
    }

    let saturation = delta / (1.0 - (2.0 * lightness - 1.0).abs());
    let hue = if maximum == red {
        60.0 * (((green - blue) / delta) % 6.0)
    } else if maximum == green {
        60.0 * ((blue - red) / delta + 2.0)
    } else {
        60.0 * ((red - green) / delta + 4.0)
    };

    (if hue < 0.0 { hue + 360.0 } else { hue }, saturation, lightness)
}
