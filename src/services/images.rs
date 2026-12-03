use std::f64::consts::PI;
use std::io::Cursor;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, GrayImage, ImageFormat, ImageReader};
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

const FINGERPRINT_SIDE: u32 = 32;
const DIFFERENCE_HASH_BITS: u32 = 4;
const SIGNATURE_DIFFERENCE_LIMIT: f32 = 8.0;
const ASPECT_RATIO_TOLERANCE: f32 = 0.02;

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
    pub perceptual_hash: i64,
    pub difference_hash: i64,
    pub image_signature: Vec<u8>,
    pub files: Vec<ProcessedFile>,
}

impl ProcessedImage {
    pub fn visual(&self) -> Visual<'_> {
        Visual {
            width: self.width,
            height: self.height,
            perceptual_hash: self.perceptual_hash,
            difference_hash: self.difference_hash,
            signature: &self.image_signature,
        }
    }
}

pub struct Fingerprint {
    pub perceptual_hash: i64,
    pub difference_hash: i64,
    pub signature: Vec<u8>,
}

impl Fingerprint {
    pub fn visual(&self, width: i32, height: i32) -> Visual<'_> {
        Visual {
            width,
            height,
            perceptual_hash: self.perceptual_hash,
            difference_hash: self.difference_hash,
            signature: &self.signature,
        }
    }
}

pub struct Visual<'a> {
    pub width: i32,
    pub height: i32,
    pub perceptual_hash: i64,
    pub difference_hash: i64,
    pub signature: &'a [u8],
}

impl Visual<'_> {
    /// Whether two images are the same picture re-encoded, rescaled, or served by
    /// different sources. The signature comparison guards against similar-looking
    /// low-frequency patterns that the hashes alone would conflate.
    pub fn is_duplicate_of(&self, other: &Visual<'_>) -> bool {
        if self.signature.len() != self.signature_size() || other.signature.len() != self.signature_size() {
            return false;
        }

        if !same_aspect_ratio((self.width, self.height), (other.width, other.height)) {
            return false;
        }

        if (self.difference_hash as u64 ^ other.difference_hash as u64).count_ones() > DIFFERENCE_HASH_BITS {
            return false;
        }

        self.signature_difference(other) <= SIGNATURE_DIFFERENCE_LIMIT
    }

    fn signature_size(&self) -> usize {
        (FINGERPRINT_SIDE * FINGERPRINT_SIDE) as usize
    }

    fn signature_difference(&self, other: &Visual<'_>) -> f32 {
        let total = self
            .signature
            .iter()
            .zip(other.signature)
            .map(|(left, right)| left.abs_diff(*right) as u32)
            .sum::<u32>();

        total as f32 / self.signature_size() as f32
    }
}

pub fn checksum(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);

    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn fingerprint_from_bytes(bytes: &[u8]) -> laravel::Result<Fingerprint> {
    let image = image::load_from_memory(bytes)
        .map_err(|error| laravel::Error::msg(format!("the image could not be decoded: {error}")))?;

    Ok(fingerprint(&fit_width(&image, MEDIUM_WIDTH)))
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
    let fingerprint = fingerprint(&medium);

    Ok(ProcessedImage {
        original_extension,
        width,
        height,
        orientation: crate::models::orientation_for(width, height),
        color,
        dominant_color,
        placeholder,
        perceptual_hash: fingerprint.perceptual_hash,
        difference_hash: fingerprint.difference_hash,
        image_signature: fingerprint.signature,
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

fn fingerprint(image: &DynamicImage) -> Fingerprint {
    let grayscale = image.to_luma8();

    Fingerprint {
        perceptual_hash: perceptual_hash(&grayscale) as i64,
        difference_hash: difference_hash(&grayscale) as i64,
        signature: signature(&grayscale),
    }
}

fn perceptual_hash(image: &GrayImage) -> u64 {
    let sample = image::imageops::resize(image, FINGERPRINT_SIDE, FINGERPRINT_SIDE, FilterType::Lanczos3);
    let basis = dct_basis();
    let mut coefficients = [0.0_f64; 64];

    for (index, coefficient) in coefficients.iter_mut().enumerate() {
        let u = index / 8;
        let v = index % 8;
        let mut total = 0.0;

        for x in 0..FINGERPRINT_SIDE as usize {
            let horizontal = basis[u][x];

            for (y, vertical) in basis[v].iter().enumerate() {
                total += horizontal * vertical * f64::from(sample.get_pixel(x as u32, y as u32)[0]);
            }
        }

        *coefficient = total;
    }

    let mut ordered = coefficients[1..].to_vec();
    ordered.sort_by(f64::total_cmp);
    let median = ordered[ordered.len() / 2];
    let mut hash = 0_u64;

    for coefficient in coefficients {
        hash = (hash << 1) | u64::from(coefficient > median);
    }

    hash
}

fn dct_basis() -> [[f64; 32]; 8] {
    let mut basis = [[0.0_f64; 32]; 8];

    for (u, row) in basis.iter_mut().enumerate() {
        let scale = if u == 0 {
            (1.0 / 32.0_f64).sqrt()
        } else {
            (2.0 / 32.0_f64).sqrt()
        };

        for (x, value) in row.iter_mut().enumerate() {
            *value = scale * (((2 * x + 1) as f64 * u as f64 * PI) / 64.0).cos();
        }
    }

    basis
}

fn difference_hash(image: &GrayImage) -> u64 {
    let sample = image::imageops::resize(image, 9, 8, FilterType::Lanczos3);
    let mut hash = 0_u64;

    for y in 0..8 {
        for x in 0..8 {
            let left = sample.get_pixel(x, y)[0];
            let right = sample.get_pixel(x + 1, y)[0];

            hash = (hash << 1) | u64::from(right > left);
        }
    }

    hash
}

fn signature(image: &GrayImage) -> Vec<u8> {
    image::imageops::resize(image, FINGERPRINT_SIDE, FINGERPRINT_SIDE, FilterType::Lanczos3).into_raw()
}

fn same_aspect_ratio(left: (i32, i32), right: (i32, i32)) -> bool {
    if left.0 <= 0 || left.1 <= 0 || right.0 <= 0 || right.1 <= 0 {
        return false;
    }

    let left = left.0 as f32 / left.1 as f32;
    let right = right.0 as f32 / right.1 as f32;

    (left - right).abs() / left.max(right) <= ASPECT_RATIO_TOLERANCE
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

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgb, RgbImage};

    fn photo_like(width: u32, height: u32) -> DynamicImage {
        DynamicImage::ImageRgb8(RgbImage::from_fn(width, height, |x, y| {
            let block = if ((x / 40) + (y / 40)) % 2 == 0 { 30 } else { 220 };

            Rgb([block, (x * 255 / width) as u8, (y * 255 / height) as u8])
        }))
    }

    fn different_picture(width: u32, height: u32) -> DynamicImage {
        DynamicImage::ImageRgb8(RgbImage::from_fn(width, height, |x, y| {
            let shade = if ((x / 100) + (y / 100)) % 2 == 0 { 20 } else { 235 };

            Rgb([shade, 128, 255 - shade])
        }))
    }

    fn encoded(image: &DynamicImage, format: ImageFormat) -> Vec<u8> {
        let mut output = Cursor::new(Vec::new());

        image
            .write_to(&mut output, format)
            .expect("the fixture image should encode");

        output.into_inner()
    }

    fn medium(image: &DynamicImage) -> DynamicImage {
        image.resize_exact(1400, 1050, FilterType::Lanczos3)
    }

    #[test]
    fn a_reencoded_copy_matches_its_source() {
        let medium = medium(&photo_like(3200, 2400));
        let left = fingerprint_from_bytes(&encoded(&medium, ImageFormat::Png)).expect("png fingerprint");
        let right = fingerprint_from_bytes(&encoded(&medium, ImageFormat::Jpeg)).expect("jpeg fingerprint");

        assert!(left.visual(1400, 1050).is_duplicate_of(&right.visual(1400, 1050)));
    }

    #[test]
    fn a_rescaled_source_matches_after_canonicalisation() {
        let large = photo_like(4000, 3000);
        let small = large.resize_exact(2800, 2100, FilterType::Lanczos3);
        let left = fingerprint(&medium(&large));
        let right = fingerprint(&medium(&small));

        assert!(left.visual(1400, 1050).is_duplicate_of(&right.visual(1400, 1050)));
    }

    #[test]
    fn an_encoded_medium_matches_the_in_memory_medium() {
        let medium = medium(&photo_like(3200, 2400));
        let left = fingerprint(&medium);
        let right = fingerprint_from_bytes(&encoded(&medium, ImageFormat::Jpeg)).expect("jpeg fingerprint");

        assert!(left.visual(1400, 1050).is_duplicate_of(&right.visual(1400, 1050)));
    }

    #[test]
    fn a_different_picture_does_not_match() {
        let left = fingerprint(&medium(&photo_like(3200, 2400)));
        let right = fingerprint(&medium(&different_picture(3200, 2400)));

        assert!(!left.visual(1400, 1050).is_duplicate_of(&right.visual(1400, 1050)));
    }
}
