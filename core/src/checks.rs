//! Friendly photo checks, based on the most common reasons governments give
//! for turning photos down (blurry, wrong size, cropped head, tilted head,
//! shadows, non-white background, another person, older than 6 months).
//!
//! Checks are hints, not a guarantee: only the passport office decides.

use crate::geom::{guides, Composed};
use crate::load::months_between;
use crate::spec::Spec;
use image::RgbImage;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Level {
    Good,
    Warn,
    Fail,
}

/// Stable ids; the apps turn them into translated sentences.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CheckId {
    FaceFound,
    NoFaceFound,
    MoreThanOnePerson,
    HeadCutOff,
    LowResolution,
    VeryLowResolution,
    HeadTilted,
    BackgroundNotWhite,
    BackgroundBusy,
    FaceTooDark,
    FaceTooBright,
    UnevenLight,
    Blurry,
    OlderThanSixMonths,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Check {
    pub id: CheckId,
    pub level: Level,
}

/// Everything the checks need to know.
pub struct Input<'a> {
    pub spec: &'a Spec,
    pub composed: &'a Composed,
    /// Faces the detector found in the original photo (None = detector not run).
    pub faces: Option<usize>,
    pub tilt_deg: f32,
    /// "YYYY-MM-DD" the photo was taken, and today's date.
    pub taken: Option<&'a str>,
    pub today: Option<&'a str>,
    pub dpi: f32,
}

pub fn run(i: &Input) -> Vec<Check> {
    let mut out = Vec::new();
    let mut add = |id, level| out.push(Check { id, level });
    match i.faces {
        Some(0) => add(CheckId::NoFaceFound, Level::Warn),
        Some(1) => add(CheckId::FaceFound, Level::Good),
        Some(_) => add(CheckId::MoreThanOnePerson, Level::Warn),
        None => {}
    }
    let c = i.composed;
    if c.outside > 0.004 {
        add(CheckId::HeadCutOff, Level::Fail);
    }
    // Source pixels behind each printed pixel at 300 dpi.
    let density = c.layout.src_per_out * i.dpi / 300.0;
    if density < 0.5 {
        add(CheckId::VeryLowResolution, Level::Fail);
    } else if density < 0.85 {
        add(CheckId::LowResolution, Level::Warn);
    }
    if i.tilt_deg.abs() > 8.0 {
        add(CheckId::HeadTilted, Level::Warn);
    }

    let img = &c.image;
    let (w, h) = (img.width() as f32, img.height() as f32);
    // Background: the two top corners, beside the head.
    let mut bg = Stats::default();
    let corner_w = (w * 0.16).max(2.0) as u32;
    let corner_h = (h * 0.22).max(2.0) as u32;
    bg.add_rect(img, 0, 0, corner_w, corner_h);
    bg.add_rect(img, img.width() - corner_w, 0, corner_w, corner_h);
    if bg.n > 0 && c.outside < 0.05 {
        if bg.mean() < 175.0 || bg.saturation() > 32.0 {
            add(CheckId::BackgroundNotWhite, Level::Warn);
        }
        if bg.std() > 24.0 {
            add(CheckId::BackgroundBusy, Level::Warn);
        }
    }
    // Face: between forehead and mouth, split into left and right halves.
    let g = guides(i.spec, i.dpi);
    let head = g.chin - g.crown;
    let fy0 = (g.crown + head * 0.30) as u32;
    let fy1 = (g.chin - head * 0.15) as u32;
    let half = (head * 0.24) as u32;
    let cx = (w / 2.0) as u32;
    if fy1 > fy0 && half > 2 && cx > half && fy1 < img.height() {
        let mut left = Stats::default();
        let mut right = Stats::default();
        left.add_rect(img, cx - half, fy0, half, fy1 - fy0);
        right.add_rect(img, cx, fy0, half, fy1 - fy0);
        let mean = (left.mean() + right.mean()) / 2.0;
        if mean < 70.0 {
            add(CheckId::FaceTooDark, Level::Warn);
        } else if mean > 232.0 {
            add(CheckId::FaceTooBright, Level::Warn);
        }
        if (left.mean() - right.mean()).abs() > 38.0 {
            add(CheckId::UnevenLight, Level::Warn);
        }
        if density >= 0.5 && sharpness(img, cx - half, fy0, half * 2, fy1 - fy0) < 18.0 {
            add(CheckId::Blurry, Level::Warn);
        }
    }
    if let (Some(t), Some(d)) = (i.taken, i.today) {
        if months_between(t, d).is_some_and(|m| m >= 6) {
            add(CheckId::OlderThanSixMonths, Level::Warn);
        }
    }
    out
}

/// The worst level in a list (Good when empty).
pub fn worst(checks: &[Check]) -> Level {
    checks.iter().map(|c| c.level).max().unwrap_or(Level::Good)
}

#[derive(Default)]
struct Stats {
    n: u64,
    sum: f64,
    sum2: f64,
    sat: f64,
}

impl Stats {
    fn add_rect(&mut self, img: &RgbImage, x0: u32, y0: u32, w: u32, h: u32) {
        for y in y0..(y0 + h).min(img.height()) {
            for x in x0..(x0 + w).min(img.width()) {
                let p = img.get_pixel(x, y);
                let l = luma(p.0);
                self.n += 1;
                self.sum += l;
                self.sum2 += l * l;
                let mx = p.0.iter().max().copied().unwrap_or(0) as f64;
                let mn = p.0.iter().min().copied().unwrap_or(0) as f64;
                self.sat += mx - mn;
            }
        }
    }
    fn mean(&self) -> f32 {
        if self.n == 0 {
            0.0
        } else {
            (self.sum / self.n as f64) as f32
        }
    }
    fn std(&self) -> f32 {
        if self.n == 0 {
            return 0.0;
        }
        let m = self.sum / self.n as f64;
        ((self.sum2 / self.n as f64 - m * m).max(0.0)).sqrt() as f32
    }
    fn saturation(&self) -> f32 {
        if self.n == 0 {
            0.0
        } else {
            (self.sat / self.n as f64) as f32
        }
    }
}

fn luma(p: [u8; 3]) -> f64 {
    0.299 * p[0] as f64 + 0.587 * p[1] as f64 + 0.114 * p[2] as f64
}

/// Variance of the Laplacian: low means soft or blurry.
fn sharpness(img: &RgbImage, x0: u32, y0: u32, w: u32, h: u32) -> f32 {
    let l = |x: u32, y: u32| luma(img.get_pixel(x, y).0);
    let (mut n, mut s, mut s2) = (0f64, 0f64, 0f64);
    let x1 = (x0 + w).min(img.width() - 1);
    let y1 = (y0 + h).min(img.height() - 1);
    for y in (y0.max(1))..y1 {
        for x in (x0.max(1))..x1 {
            let v = 4.0 * l(x, y) - l(x - 1, y) - l(x + 1, y) - l(x, y - 1) - l(x, y + 1);
            n += 1.0;
            s += v;
            s2 += v * v;
        }
    }
    if n == 0.0 {
        return 0.0;
    }
    let m = s / n;
    (s2 / n - m * m).max(0.0) as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::{compose, Marks, Pt};
    use image::Rgb;

    fn synthetic(bg: [u8; 3], left_face: u8, right_face: u8) -> RgbImage {
        let mut img = RgbImage::from_pixel(1200, 1500, Rgb(bg));
        for (x, y, p) in img.enumerate_pixels_mut() {
            let (dx, dy) = (x as f32 - 600.0, y as f32 - 650.0);
            if (dx / 230.0).powi(2) + (dy / 300.0).powi(2) < 1.0 {
                let base = if dx < 0.0 { left_face } else { right_face };
                // Fine texture so the blur check sees detail.
                let t = if (x / 3 + y / 3) % 2 == 0 { 30 } else { 0 };
                *p = Rgb([base.saturating_add(t), base, base.saturating_sub(10)]);
            }
        }
        img
    }

    fn run_on(img: &RgbImage, taken: Option<&str>) -> Vec<Check> {
        let spec = Spec::by_id("us-passport").unwrap();
        let m = Marks {
            crown: Pt::new(600.0, 350.0),
            chin: Pt::new(600.0, 950.0),
        };
        let c = compose(img, spec, &m, 300.0);
        run(&Input {
            spec,
            composed: &c,
            faces: Some(1),
            tilt_deg: m.tilt_deg(),
            taken,
            today: Some("2026-12-14"),
            dpi: 300.0,
        })
    }

    fn ids(c: &[Check]) -> Vec<CheckId> {
        c.iter().map(|c| c.id).collect()
    }

    #[test]
    fn good_photo_passes() {
        let c = run_on(&synthetic([245, 245, 242], 170, 170), Some("2026-11-30"));
        assert_eq!(worst(&c), Level::Good, "{:?}", ids(&c));
    }

    #[test]
    fn blue_wall_and_side_shadow_are_flagged() {
        let c = run_on(&synthetic([60, 90, 200], 200, 110), None);
        let ids = ids(&c);
        assert!(ids.contains(&CheckId::BackgroundNotWhite), "{ids:?}");
        assert!(ids.contains(&CheckId::UnevenLight), "{ids:?}");
    }

    #[test]
    fn old_photo_is_flagged() {
        let c = run_on(&synthetic([245, 245, 245], 170, 170), Some("2026-03-01"));
        assert!(ids(&c).contains(&CheckId::OlderThanSixMonths));
    }

    #[test]
    fn flat_face_reads_as_blurry() {
        let mut img = RgbImage::from_pixel(1200, 1500, Rgb([245, 245, 245]));
        for (x, y, p) in img.enumerate_pixels_mut() {
            let (dx, dy) = (x as f32 - 600.0, y as f32 - 650.0);
            if (dx / 230.0).powi(2) + (dy / 300.0).powi(2) < 1.0 {
                *p = Rgb([170, 160, 150]);
            }
        }
        assert!(ids(&run_on(&img, None)).contains(&CheckId::Blurry));
    }
}
