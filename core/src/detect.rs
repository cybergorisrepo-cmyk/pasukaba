//! Finding the face, on the device, with the SeetaFace frontal detector
//! (BSD-2-Clause, via the `rustface` crate). Nothing is uploaded anywhere.

use crate::geom::{Marks, Pt};
use image::{imageops, GrayImage, RgbImage};

static MODEL: &[u8] = include_bytes!("../assets/seeta_fd_frontal_v1.0.bin");

/// A face the detector found, in source pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Face {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub score: f32,
}

/// Where the top of the head and the chin sit relative to the detector's box.
/// Calibrated on studio-style portraits: the box spans eyebrows to chin.
const CROWN_ABOVE_BOX: f32 = 0.50;
const CHIN_BELOW_BOX_TOP: f32 = 1.16;

impl Face {
    /// First guess at the marks; the person fine-tunes them by dragging.
    pub fn marks(&self) -> Marks {
        let cx = self.x + self.w / 2.0;
        Marks {
            crown: Pt::new(cx, self.y - CROWN_ABOVE_BOX * self.h),
            chin: Pt::new(cx, self.y + CHIN_BELOW_BOX_TOP * self.h),
        }
    }
}

/// Finds faces, biggest first. Large photos are shrunk to about 1000 px first
/// so this stays well under a second on an ordinary laptop.
pub fn find_faces(img: &RgbImage) -> Vec<Face> {
    let gray: GrayImage = imageops::grayscale(img);
    let (w, h) = gray.dimensions();
    let longest = w.max(h).max(1);
    let k = if longest > 1000 {
        1000.0 / longest as f32
    } else {
        1.0
    };
    let small = if k < 1.0 {
        imageops::resize(
            &gray,
            ((w as f32 * k).round() as u32).max(1),
            ((h as f32 * k).round() as u32).max(1),
            imageops::FilterType::Triangle,
        )
    } else {
        gray
    };
    let model = match rustface::read_model(std::io::Cursor::new(MODEL)) {
        Ok(m) => m,
        Err(_) => return Vec::new(),
    };
    let mut det = rustface::create_detector_with_model(model);
    let min_side = small.width().min(small.height());
    det.set_min_face_size((min_side / 12).clamp(20, 200));
    det.set_score_thresh(2.0);
    det.set_pyramid_scale_factor(0.8);
    det.set_slide_window_step(4, 4);
    let (sw, sh) = small.dimensions();
    let mut faces: Vec<Face> = det
        .detect(&rustface::ImageData::new(&small, sw, sh))
        .into_iter()
        .map(|f| {
            let b = f.bbox();
            Face {
                x: b.x() as f32 / k,
                y: b.y() as f32 / k,
                w: b.width() as f32 / k,
                h: b.height() as f32 / k,
                score: f.score() as f32,
            }
        })
        .collect();
    faces.sort_by(|a, b| (b.w * b.h).total_cmp(&(a.w * a.h)));
    faces
}

/// Marks for the main face, or a centred guess when none is found.
pub fn auto_marks(img: &RgbImage) -> (Marks, usize) {
    let faces = find_faces(img);
    let (w, h) = img.dimensions();
    match faces.first() {
        Some(f) => (f.marks().clamped(w, h), faces.len()),
        None => (Marks::guess(w, h), 0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blank_photo_has_no_face_and_gets_a_centred_guess() {
        let img = RgbImage::from_pixel(640, 800, image::Rgb([240, 240, 240]));
        let (m, n) = auto_marks(&img);
        assert_eq!(n, 0);
        assert!((m.crown.x - 320.0).abs() < 1.0);
    }

    #[test]
    fn model_loads() {
        assert!(rustface::read_model(std::io::Cursor::new(MODEL)).is_ok());
    }
}
