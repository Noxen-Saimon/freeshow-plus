mod scanner;
mod search;
mod zip_engine;

use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};

use fast_image_resize as fr;
use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::PngEncoder;
use image::{ColorType, DynamicImage, GenericImageView, ImageEncoder, RgbaImage};
use napi::bindgen_prelude::*;
use napi_derive::napi;

pub use scanner::{scan_media_folder, scan_shows_folder, ScannedMediaEntry, ScannedShowMeta};
pub use search::{
    index_bible, index_shows, search_bible, search_shows, BibleSearchHit, BibleVerseEntry, ShowIndexEntry, ShowSearchHit,
};
pub use zip_engine::{compress_zip_entries, decompress_zip_file, RustZipExtractedEntry, RustZipInputEntry};

#[napi(object)]
pub struct RustEngineInfo {
    pub version: String,
    pub modules: Vec<String>,
    pub indexed_shows: u32,
    pub indexed_bibles: u32,
}

#[napi]
pub fn get_rust_engine_info() -> RustEngineInfo {
    let (indexed_shows, indexed_bibles) = search::indexed_counts();
    RustEngineInfo {
        version: env!("CARGO_PKG_VERSION").to_string(),
        modules: vec![
            "Thumbnails".to_string(),
            "Search".to_string(),
            "Scanner".to_string(),
            "ZIP".to_string(),
        ],
        indexed_shows,
        indexed_bibles,
    }
}

fn resize_preserving_aspect(img: &DynamicImage, max_width: u32) -> std::result::Result<RgbaImage, String> {
    let (src_w, src_h) = img.dimensions();
    if src_w == 0 || src_h == 0 {
        return Err("Image has zero dimension".to_string());
    }

    let clamped_max = max_width.clamp(16, 4096);
    if src_w <= clamped_max {
        return Ok(img.to_rgba8());
    }

    let dst_w = clamped_max;
    let dst_h = ((src_h as f64) * (dst_w as f64) / (src_w as f64)).round().max(1.0) as u32;

    let src_rgba = img.to_rgba8();
    let src_image = fr::images::Image::from_vec_u8(src_w, src_h, src_rgba.into_raw(), fr::PixelType::U8x4)
        .map_err(|e| format!("Failed to wrap source image: {e}"))?;
    let mut dst_image = fr::images::Image::new(dst_w, dst_h, fr::PixelType::U8x4);

    let mut resizer = fr::Resizer::new();
    let options = fr::ResizeOptions::new().resize_alg(fr::ResizeAlg::Convolution(fr::FilterType::Bilinear));
    resizer
        .resize(&src_image, &mut dst_image, Some(&options))
        .map_err(|e| format!("Failed to resize image: {e}"))?;

    RgbaImage::from_raw(dst_w, dst_h, dst_image.into_vec())
        .ok_or_else(|| "Failed to construct resized RGBA buffer".to_string())
}

fn rgba_to_rgb_on_black(rgba: &RgbaImage) -> Vec<u8> {
    let mut rgb = Vec::with_capacity((rgba.width() * rgba.height() * 3) as usize);
    for px in rgba.pixels() {
        let alpha = px[3] as u16;
        if alpha == 255 {
            rgb.push(px[0]);
            rgb.push(px[1]);
            rgb.push(px[2]);
        } else if alpha == 0 {
            rgb.push(0);
            rgb.push(0);
            rgb.push(0);
        } else {
            rgb.push(((px[0] as u16 * alpha) / 255) as u8);
            rgb.push(((px[1] as u16 * alpha) / 255) as u8);
            rgb.push(((px[2] as u16 * alpha) / 255) as u8);
        }
    }
    rgb
}

fn generate_thumbnail_file_sync(input_path: &Path, output_path: &Path, max_width: u32) -> std::result::Result<bool, String> {
    let img = image::ImageReader::open(input_path)
        .map_err(|e| format!("Failed to open image: {e}"))?
        .with_guessed_format()
        .map_err(|e| format!("Failed to guess image format: {e}"))?
        .decode()
        .map_err(|e| format!("Failed to decode image: {e}"))?;

    let resized = resize_preserving_aspect(&img, max_width)?;

    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed to create thumbnail directory: {e}"))?;
    }

    let mut png_bytes = Vec::new();
    let encoder = PngEncoder::new(&mut png_bytes);
    encoder
        .write_image(resized.as_raw(), resized.width(), resized.height(), ColorType::Rgba8.into())
        .map_err(|e| format!("Failed to encode PNG: {e}"))?;

    // Atomic write via temporary file in the same directory so readers never see partial PNGs
    let file_name = output_path.file_name().and_then(|n| n.to_str()).unwrap_or("thumb.png");
    let tmp_path = output_path.with_file_name(format!(".{}.{}.tmp", file_name, std::process::id()));
    fs::write(&tmp_path, &png_bytes).map_err(|e| format!("Failed to write temp thumbnail: {e}"))?;
    if let Err(err) = fs::rename(&tmp_path, output_path) {
        let _ = fs::remove_file(&tmp_path);
        if output_path.exists() {
            return Ok(true);
        }
        return Err(format!("Failed to finalize thumbnail: {err}"));
    }

    Ok(true)
}

fn generate_remote_jpeg_sync(input_path: &Path, max_width: u32, quality: u8) -> std::result::Result<Vec<u8>, String> {
    let img = image::ImageReader::open(input_path)
        .map_err(|e| format!("Failed to open image: {e}"))?
        .with_guessed_format()
        .map_err(|e| format!("Failed to guess image format: {e}"))?
        .decode()
        .map_err(|e| format!("Failed to decode image: {e}"))?;

    let resized = resize_preserving_aspect(&img, max_width)?;
    let rgb = rgba_to_rgb_on_black(&resized);

    let mut out = Cursor::new(Vec::new());
    let mut encoder = JpegEncoder::new_with_quality(&mut out, quality.clamp(30, 95));
    encoder
        .encode(&rgb, resized.width(), resized.height(), ColorType::Rgb8.into())
        .map_err(|e| format!("Failed to encode JPEG: {e}"))?;

    Ok(out.into_inner())
}

pub struct ThumbnailFileTask {
    input_path: PathBuf,
    output_path: PathBuf,
    max_width: u32,
}

impl Task for ThumbnailFileTask {
    type Output = bool;
    type JsValue = bool;

    fn compute(&mut self) -> Result<Self::Output> {
        generate_thumbnail_file_sync(&self.input_path, &self.output_path, self.max_width)
            .map_err(|e| Error::new(Status::GenericFailure, e))
    }

    fn resolve(&mut self, _env: Env, output: Self::Output) -> Result<Self::JsValue> {
        Ok(output)
    }
}

pub struct RemoteJpegTask {
    input_path: PathBuf,
    max_width: u32,
    quality: u8,
}

impl Task for RemoteJpegTask {
    type Output = Vec<u8>;
    type JsValue = Buffer;

    fn compute(&mut self) -> Result<Self::Output> {
        generate_remote_jpeg_sync(&self.input_path, self.max_width, self.quality)
            .map_err(|e| Error::new(Status::GenericFailure, e))
    }

    fn resolve(&mut self, _env: Env, output: Self::Output) -> Result<Self::JsValue> {
        Ok(output.into())
    }
}

#[napi]
pub fn generate_image_thumbnail(input_path: String, output_path: String, max_width: u32) -> AsyncTask<ThumbnailFileTask> {
    AsyncTask::new(ThumbnailFileTask {
        input_path: PathBuf::from(input_path),
        output_path: PathBuf::from(output_path),
        max_width,
    })
}

#[napi]
pub fn generate_remote_jpeg_buffer(input_path: String, max_width: u32, quality: Option<u32>) -> AsyncTask<RemoteJpegTask> {
    let q = quality.unwrap_or(78).clamp(30, 95) as u8;
    AsyncTask::new(RemoteJpegTask {
        input_path: PathBuf::from(input_path),
        max_width,
        quality: q,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_file(name: &str) -> PathBuf {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        std::env::temp_dir().join(format!("freeshow_rust_test_{nanos}_{name}"))
    }

    #[test]
    fn resizes_large_image_and_preserves_aspect_ratio() {
        let img = DynamicImage::ImageRgba8(RgbaImage::from_pixel(1600, 900, Rgba([20, 120, 220, 255])));
        let resized = resize_preserving_aspect(&img, 400).expect("resize should succeed");
        assert_eq!(resized.width(), 400);
        assert_eq!(resized.height(), 225);
    }

    #[test]
    fn does_not_upscale_small_image() {
        let img = DynamicImage::ImageRgba8(RgbaImage::from_pixel(200, 100, Rgba([255, 0, 0, 255])));
        let resized = resize_preserving_aspect(&img, 500).expect("resize should succeed");
        assert_eq!(resized.width(), 200);
        assert_eq!(resized.height(), 100);
    }

    #[test]
    fn generates_png_thumbnail_and_remote_jpeg_end_to_end() {
        let src = temp_file("src.png");
        let dst = temp_file("dst.png");

        let mut raw = RgbaImage::from_pixel(1200, 600, Rgba([40, 160, 80, 128]));
        raw.put_pixel(0, 0, Rgba([255, 255, 255, 255]));
        raw.save(&src).expect("save src png");

        let ok = generate_thumbnail_file_sync(&src, &dst, 300).expect("png thumbnail");
        assert!(ok);
        let loaded = image::open(&dst).expect("open dst png");
        assert_eq!(loaded.dimensions(), (300, 150));

        let jpeg = generate_remote_jpeg_sync(&src, 320, 78).expect("remote jpeg");
        assert!(jpeg.len() > 100);
        assert_eq!(&jpeg[0..2], &[0xFF, 0xD8]);

        let _ = fs::remove_file(&src);
        let _ = fs::remove_file(&dst);
    }

    #[test]
    fn returns_err_on_corrupt_file_without_panicking() {
        let bad = temp_file("corrupt.jpg");
        fs::write(&bad, b"not an image").unwrap();
        assert!(generate_remote_jpeg_sync(&bad, 320, 78).is_err());
        let _ = fs::remove_file(&bad);
    }

    #[test]
    fn searches_shows_and_bible_with_diacritics_and_fuzzy() {
        let indexed = search::index_shows_sync(vec![
            ShowIndexEntry {
                id: "s1".into(),
                name: "Bapa Engkau Sungguh Baik".into(),
                category: Some("worship".into()),
                number: Some("KJ12".into()),
                ccli: Some("12345".into()),
                lyrics: Some("Kasih-Mu melimpah di hidupku".into()),
            },
            ShowIndexEntry {
                id: "s2".into(),
                name: "Ku Mau Cinta Yesus".into(),
                category: Some("archive".into()),
                number: None,
                ccli: None,
                lyrics: Some("Meskipun badai silih berganti".into()),
            },
        ]);
        assert_eq!(indexed, 2);

        let exact_num = search::search_shows_sync("kj12", &[], None, 20);
        assert_eq!(exact_num[0].id, "s1");
        assert_eq!(exact_num[0].score, 100);

        let lyric_hit = search::search_shows_sync("melimpah hidupku", &["archive".into()], None, 20);
        assert_eq!(lyric_hit.len(), 1);
        assert_eq!(lyric_hit[0].id, "s1");

        // Fuzzy typo tolerance
        let fuzzy_hit = search::search_shows_sync("bapa engkau sunguh baik", &[], None, 20);
        assert_eq!(fuzzy_hit[0].id, "s1");

        // Bible search
        let bcount = search::index_bible_sync(
            "tb".into(),
            vec![
                BibleVerseEntry {
                    book: 43,
                    book_name: "Yohanes".into(),
                    chapter: 3,
                    verse: 16,
                    text: "Karena begitu besar kasih Allah akan dunia ini".into(),
                },
                BibleVerseEntry {
                    book: 19,
                    book_name: "Mazmur".into(),
                    chapter: 23,
                    verse: 1,
                    text: "TUHAN adalah gembalaku takkan kekurangan aku".into(),
                },
            ],
        );
        assert_eq!(bcount, 2);
        let bhits = search::search_bible_sync("tb", "kasih allah", Some(43), 20);
        assert_eq!(bhits.len(), 1);
        assert_eq!(bhits[0].reference, "43.3.16");
    }

    #[test]
    fn scans_shows_folder_in_parallel() {
        let dir = temp_file("shows_dir");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("Lagu Test.show"),
            r#"["show-1",{"name":"Lagu Test","category":"song","timestamps":{"created":1},"slides":{"a":{"items":[{"lines":[{"text":[{"value":"Haleluya"}]}]}]}},"layouts":{"l1":{"slides":[{"id":"a"}]}}}]"#,
        )
        .unwrap();
        fs::write(dir.join("Corrupt.show"), "not-json").unwrap();

        let scanned = scanner::scan_shows_folder_sync(&dir).expect("scan ok");
        assert_eq!(scanned.len(), 1);
        assert_eq!(scanned[0].id, "show-1");
        assert_eq!(scanned[0].name, "Lagu Test");
        assert!(scanned[0].has_content);

        let _ = fs::remove_dir_all(&dir);
    }
}
