//! Files people take away: a digital photo for online forms, and print sheets
//! (JPEG, PNG or PDF). New files carry no EXIF, so no location or camera data
//! leaves with them.

use crate::geom::{compose, Marks};
use crate::sheet::{self, Paper};
use crate::spec::{Spec, MM_PER_INCH};
use image::codecs::jpeg::JpegEncoder;
use image::{ImageFormat, RgbImage};
use std::io::Cursor;

/// Print resolution for sheets and printed photos.
pub const PRINT_DPI: f32 = 300.0;
/// Resolution for digital photos (capped by each form's pixel limits).
pub const DIGITAL_DPI: f32 = 600.0;

pub fn jpeg(img: &RgbImage, quality: u8) -> Vec<u8> {
    let mut out = Vec::new();
    let mut enc = JpegEncoder::new_with_quality(&mut out, quality);
    // Encoding an in-memory RGB image cannot fail.
    let _ = enc.encode_image(img);
    out
}

/// Best-quality JPEG that fits in `max_bytes` (0 = no limit).
pub fn jpeg_fitting(img: &RgbImage, max_bytes: u64) -> Vec<u8> {
    let mut q = 95u8;
    loop {
        let bytes = jpeg(img, q);
        if max_bytes == 0 || bytes.len() as u64 <= max_bytes || q <= 40 {
            return bytes;
        }
        q -= 5;
    }
}

pub fn png(img: &RgbImage) -> Vec<u8> {
    let mut out = Vec::new();
    let _ = img.write_to(&mut Cursor::new(&mut out), ImageFormat::Png);
    out
}

/// The digital photo for online applications, sized to the form's limits.
pub fn digital(src: &RgbImage, spec: &Spec, marks: &Marks) -> (RgbImage, Vec<u8>) {
    let mut dpi = DIGITAL_DPI;
    let mut max_bytes = 0;
    if let Some(d) = spec.digital {
        let w_at = |dpi: f32| spec.width_mm / MM_PER_INCH * dpi;
        if d.max_w > 0 && w_at(dpi) > d.max_w as f32 {
            dpi = d.max_w as f32 / spec.width_mm * MM_PER_INCH;
        }
        if w_at(dpi) < d.min_w as f32 {
            dpi = d.min_w as f32 / spec.width_mm * MM_PER_INCH;
        }
        max_bytes = d.max_bytes;
    }
    let c = compose(src, spec, marks, dpi);
    let bytes = jpeg_fitting(&c.image, max_bytes);
    (c.image, bytes)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SheetFormat {
    Jpeg,
    Png,
    Pdf,
}

/// A print sheet of `copies` photos on `paper`.
pub fn sheet(
    src: &RgbImage,
    spec: &Spec,
    marks: &Marks,
    paper: Paper,
    copies: usize,
    format: SheetFormat,
    ruler_text: &str,
) -> Vec<u8> {
    let photo = compose(src, spec, marks, PRINT_DPI).image;
    let plan = sheet::plan(spec, paper, copies);
    let page = sheet::render(&plan, &photo, PRINT_DPI, ruler_text);
    match format {
        SheetFormat::Jpeg => jpeg(&page, 95),
        SheetFormat::Png => png(&page),
        SheetFormat::Pdf => crate::pdf::single_image(
            &jpeg(&page, 95),
            page.width(),
            page.height(),
            plan.page_w,
            plan.page_h,
            &format!("Pasukaba {} photos", spec.name),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::Pt;
    use image::Rgb;

    fn photo() -> (RgbImage, Marks) {
        let mut img = RgbImage::from_pixel(2000, 2400, Rgb([240, 240, 238]));
        for (x, y, p) in img.enumerate_pixels_mut() {
            *p = Rgb([(x % 251) as u8, (y % 241) as u8, ((x + y) % 239) as u8]);
        }
        (
            img,
            Marks {
                crown: Pt::new(1000.0, 600.0),
                chin: Pt::new(1000.0, 1500.0),
            },
        )
    }

    #[test]
    fn us_visa_file_meets_the_form_limits() {
        let (img, m) = photo();
        let spec = Spec::by_id("us-visa").unwrap();
        let (out, bytes) = digital(&img, spec, &m);
        assert_eq!(out.dimensions(), (1200, 1200));
        assert!(bytes.len() as u64 <= 240 * 1024, "{}", bytes.len());
        assert_eq!(&bytes[..2], &[0xFF, 0xD8]);
    }

    #[test]
    fn exports_have_no_exif() {
        let (img, m) = photo();
        let spec = Spec::by_id("uk-passport").unwrap();
        let (_, bytes) = digital(&img, spec, &m);
        assert!(!bytes.windows(4).any(|w| w == b"Exif"));
    }

    #[test]
    fn sheet_formats() {
        let (img, m) = photo();
        let spec = Spec::by_id("us-passport").unwrap();
        let pdf = sheet(
            &img,
            spec,
            &m,
            Paper::In4x6,
            2,
            SheetFormat::Pdf,
            "Print at 100%",
        );
        assert!(pdf.starts_with(b"%PDF"));
        let png = sheet(&img, spec, &m, Paper::In4x6, 2, SheetFormat::Png, "x");
        let back = image::load_from_memory(&png).unwrap();
        assert_eq!((back.width(), back.height()), (1200, 1800));
    }
}
