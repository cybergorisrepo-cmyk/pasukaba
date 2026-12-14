//! Opening photos: any common format, turned the right way up (phone photos
//! store their rotation in EXIF), with the date it was taken when known.

use image::{DynamicImage, ImageDecoder, ImageReader, RgbImage};
use std::io::Cursor;

/// Photos larger than this (in megapixels) are shrunk on load; passport photos
/// never need more and huge panoramas would waste memory.
const MAX_MEGAPIXELS: f32 = 40.0;

pub struct Loaded {
    pub image: RgbImage,
    /// "YYYY-MM-DD" from EXIF DateTimeOriginal, when present.
    pub taken: Option<String>,
}

#[derive(Debug)]
pub enum LoadError {
    /// Not a picture we can read (or a damaged file).
    NotAPhoto(String),
    /// Too small to make a sharp passport photo at all.
    TooSmall(u32, u32),
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoadError::NotAPhoto(e) => write!(f, "not a readable photo: {e}"),
            LoadError::TooSmall(w, h) => write!(f, "photo too small ({w}x{h})"),
        }
    }
}

pub fn load_bytes(bytes: &[u8]) -> Result<Loaded, LoadError> {
    let bad = |e: &dyn std::fmt::Display| LoadError::NotAPhoto(e.to_string());
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| bad(&e))?;
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(1 << 30);
    reader.limits(limits);
    let mut dec = reader.into_decoder().map_err(|e| bad(&e))?;
    let orientation = dec.orientation().ok();
    let mut img = DynamicImage::from_decoder(dec).map_err(|e| bad(&e))?;
    if let Some(o) = orientation {
        img.apply_orientation(o);
    }
    let (w, h) = (img.width(), img.height());
    if w.min(h) < 200 {
        return Err(LoadError::TooSmall(w, h));
    }
    let mp = w as f32 * h as f32 / 1.0e6;
    if mp > MAX_MEGAPIXELS {
        let k = (MAX_MEGAPIXELS / mp).sqrt();
        img = img.resize(
            (w as f32 * k) as u32,
            (h as f32 * k) as u32,
            image::imageops::FilterType::Triangle,
        );
    }
    Ok(Loaded {
        image: img.to_rgb8(),
        taken: exif_date(bytes),
    })
}

fn exif_date(bytes: &[u8]) -> Option<String> {
    let exif = exif::Reader::new()
        .read_from_container(&mut Cursor::new(bytes))
        .ok()?;
    let field = exif
        .get_field(exif::Tag::DateTimeOriginal, exif::In::PRIMARY)
        .or_else(|| exif.get_field(exif::Tag::DateTime, exif::In::PRIMARY))?;
    let s = field.display_value().to_string();
    // "2026-03-01 10:22:33" or "2026:03:01 10:22:33"
    let d = s.get(..10)?.replace(':', "-");
    let ok = d.len() == 10
        && d.chars().enumerate().all(|(i, c)| {
            if i == 4 || i == 7 {
                c == '-'
            } else {
                c.is_ascii_digit()
            }
        });
    ok.then_some(d)
}

/// Whole months between two "YYYY-MM-DD" dates (b after a), rounded down.
pub fn months_between(a: &str, b: &str) -> Option<i32> {
    let p = |s: &str| -> Option<(i32, i32, i32)> {
        Some((
            s.get(0..4)?.parse().ok()?,
            s.get(5..7)?.parse().ok()?,
            s.get(8..10)?.parse().ok()?,
        ))
    };
    let (y1, m1, d1) = p(a)?;
    let (y2, m2, d2) = p(b)?;
    let mut m = (y2 - y1) * 12 + (m2 - m1);
    if d2 < d1 {
        m -= 1;
    }
    Some(m)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_garbage_and_tiny() {
        assert!(matches!(load_bytes(b"hello"), Err(LoadError::NotAPhoto(_))));
        let mut png = Vec::new();
        RgbImage::new(50, 50)
            .write_to(&mut Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        assert!(matches!(load_bytes(&png), Err(LoadError::TooSmall(50, 50))));
    }

    #[test]
    fn month_math() {
        assert_eq!(months_between("2026-01-15", "2026-07-15"), Some(6));
        assert_eq!(months_between("2026-01-15", "2026-07-14"), Some(5));
        assert_eq!(months_between("2025-12-31", "2026-01-01"), Some(0));
        assert_eq!(months_between("bad", "2026-01-01"), None);
    }
}
