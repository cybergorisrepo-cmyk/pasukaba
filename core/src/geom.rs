//! Turning a photo plus two marks (top of head, bottom of chin) into a
//! correctly sized, straightened passport photo.

use crate::spec::{mm_to_px, Spec, MM_PER_INCH};
use image::{Rgb, RgbImage};
use serde::{Deserialize, Serialize};

/// A point in source-photo pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Pt {
    pub x: f32,
    pub y: f32,
}

impl Pt {
    pub const fn new(x: f32, y: f32) -> Pt {
        Pt { x, y }
    }
    fn dist(self, o: Pt) -> f32 {
        ((self.x - o.x).powi(2) + (self.y - o.y).powi(2)).sqrt()
    }
}

/// Where the head is in the source photo. The line from `crown` to `chin` sets
/// the head size, the left/right position and the tilt all at once.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Marks {
    /// Top of the head (hair included).
    pub crown: Pt,
    /// Bottom of the chin.
    pub chin: Pt,
}

impl Marks {
    pub fn head_len(&self) -> f32 {
        self.crown.dist(self.chin)
    }
    /// Head tilt in degrees; 0 = upright, positive = top of head leans right.
    pub fn tilt_deg(&self) -> f32 {
        (self.crown.x - self.chin.x)
            .atan2(self.chin.y - self.crown.y)
            .to_degrees()
    }
    /// Sensible starting marks for a photo when no face was found: a head in the
    /// middle, 45% of the photo tall.
    pub fn guess(w: u32, h: u32) -> Marks {
        let (w, h) = (w as f32, h as f32);
        Marks {
            crown: Pt::new(w / 2.0, h * 0.18),
            chin: Pt::new(w / 2.0, h * 0.63),
        }
    }
    /// Keeps both marks inside the photo and at least a few pixels apart.
    pub fn clamped(mut self, w: u32, h: u32) -> Marks {
        let c = |p: Pt| Pt::new(p.x.clamp(0.0, w as f32), p.y.clamp(0.0, h as f32));
        self.crown = c(self.crown);
        self.chin = c(self.chin);
        if self.head_len() < 8.0 {
            self.chin = Pt::new(self.crown.x, (self.crown.y + 8.0).min(h as f32));
            if self.head_len() < 8.0 {
                self.crown = Pt::new(self.chin.x, (self.chin.y - 8.0).max(0.0));
            }
        }
        self
    }
}

/// How a finished photo maps back into the source photo.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub out_w: u32,
    pub out_h: u32,
    /// Source pixels per output pixel.
    pub src_per_out: f32,
    origin: Pt,
    /// Unit vector pointing "right" in the output, in source pixels.
    ex: Pt,
    /// Unit vector pointing "down" in the output, in source pixels.
    ey: Pt,
}

impl Layout {
    pub fn new(spec: &Spec, marks: &Marks, dpi: f32) -> Layout {
        let (out_w, out_h) = spec.pixels(dpi);
        let px_per_mm = dpi / MM_PER_INCH;
        let head_out = spec.head_target_mm() * px_per_mm;
        let top_out = spec.crown_top_mm() * px_per_mm;
        let len = marks.head_len().max(1.0);
        let ey = Pt::new(
            (marks.chin.x - marks.crown.x) / len,
            (marks.chin.y - marks.crown.y) / len,
        );
        let ex = Pt::new(ey.y, -ey.x);
        let s = len / head_out;
        // Output (u, v) -> source: crown + ex*(u - w/2)*s + ey*(v - top)*s.
        let (cu, cv) = (out_w as f32 / 2.0, top_out);
        let origin = Pt::new(
            marks.crown.x - (ex.x * cu + ey.x * cv) * s,
            marks.crown.y - (ex.y * cu + ey.y * cv) * s,
        );
        Layout {
            out_w,
            out_h,
            src_per_out: s,
            origin,
            ex,
            ey,
        }
    }

    /// Source position of the centre of output pixel (u, v).
    pub fn to_src(&self, u: f32, v: f32) -> Pt {
        let (u, v) = (u * self.src_per_out, v * self.src_per_out);
        Pt::new(
            self.origin.x + self.ex.x * u + self.ey.x * v,
            self.origin.y + self.ex.y * u + self.ey.y * v,
        )
    }

    /// The four corners of the finished photo, in source pixels (clockwise from top-left).
    pub fn corners(&self) -> [Pt; 4] {
        let (w, h) = (self.out_w as f32, self.out_h as f32);
        [
            self.to_src(0.0, 0.0),
            self.to_src(w, 0.0),
            self.to_src(w, h),
            self.to_src(0.0, h),
        ]
    }
}

/// Result of composing: the photo and how much of it had to be filled in.
pub struct Composed {
    pub image: RgbImage,
    /// Share of output pixels that fell outside the source photo (filled white).
    pub outside: f32,
    pub layout: Layout,
}

/// Renders the finished photo at `dpi` with bilinear sampling (supersampled
/// 2×2 when shrinking a lot, so fine hair doesn't shimmer).
pub fn compose(src: &RgbImage, spec: &Spec, marks: &Marks, dpi: f32) -> Composed {
    let layout = Layout::new(spec, marks, dpi);
    let mut out = RgbImage::new(layout.out_w, layout.out_h);
    let (sw, sh) = (src.width() as f32, src.height() as f32);
    let ss: &[(f32, f32)] = if layout.src_per_out > 1.6 {
        &[(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)]
    } else {
        &[(0.5, 0.5)]
    };
    let mut outside = 0u64;
    for v in 0..layout.out_h {
        for u in 0..layout.out_w {
            let mut acc = [0f32; 3];
            let mut miss = 0;
            for &(du, dv) in ss {
                let p = layout.to_src(u as f32 + du, v as f32 + dv);
                if p.x < 0.0 || p.y < 0.0 || p.x > sw || p.y > sh {
                    miss += 1;
                    for a in &mut acc {
                        *a += 255.0;
                    }
                } else {
                    let c = bilinear(src, p.x - 0.5, p.y - 0.5);
                    for i in 0..3 {
                        acc[i] += c[i];
                    }
                }
            }
            if miss * 2 > ss.len() {
                outside += 1;
            }
            let n = ss.len() as f32;
            out.put_pixel(
                u,
                v,
                Rgb([
                    (acc[0] / n).round().clamp(0.0, 255.0) as u8,
                    (acc[1] / n).round().clamp(0.0, 255.0) as u8,
                    (acc[2] / n).round().clamp(0.0, 255.0) as u8,
                ]),
            );
        }
    }
    let total = (layout.out_w as u64 * layout.out_h as u64).max(1);
    Composed {
        image: out,
        outside: outside as f32 / total as f32,
        layout,
    }
}

fn bilinear(img: &RgbImage, x: f32, y: f32) -> [f32; 3] {
    let (w, h) = (img.width() as i64, img.height() as i64);
    let x0 = x.floor();
    let y0 = y.floor();
    let fx = x - x0;
    let fy = y - y0;
    let get = |xi: i64, yi: i64| {
        let p = img.get_pixel(xi.clamp(0, w - 1) as u32, yi.clamp(0, h - 1) as u32);
        [p[0] as f32, p[1] as f32, p[2] as f32]
    };
    let (xi, yi) = (x0 as i64, y0 as i64);
    let a = get(xi, yi);
    let b = get(xi + 1, yi);
    let c = get(xi, yi + 1);
    let d = get(xi + 1, yi + 1);
    let mut r = [0f32; 3];
    for i in 0..3 {
        let top = a[i] + (b[i] - a[i]) * fx;
        let bot = c[i] + (d[i] - c[i]) * fx;
        r[i] = top + (bot - top) * fy;
    }
    r
}

/// Pixel rows of the guide lines on a finished photo: allowed top-of-head band
/// and chin line, for drawing overlays. Values are output-pixel y positions.
pub struct Guides {
    pub crown: f32,
    pub chin: f32,
    pub head_min_top: f32,
    pub head_max_top: f32,
    pub eyes: Option<(f32, f32)>,
}

pub fn guides(spec: &Spec, dpi: f32) -> Guides {
    let k = dpi / MM_PER_INCH;
    let top = spec.crown_top_mm();
    let chin = top + spec.head_target_mm();
    Guides {
        crown: top * k,
        chin: chin * k,
        head_min_top: (chin - spec.head_min_mm) * k,
        head_max_top: (chin - spec.head_max_mm) * k,
        eyes: spec
            .eyes_from_bottom_mm
            .map(|(lo, hi)| ((spec.height_mm - hi) * k, (spec.height_mm - lo) * k)),
    }
}

/// Convenience: output size in pixels for a physical size.
pub fn size_px(w_mm: f32, h_mm: f32, dpi: f32) -> (u32, u32) {
    (mm_to_px(w_mm, dpi), mm_to_px(h_mm, dpi))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spec::SPECS;

    fn us() -> &'static Spec {
        Spec::by_id("us-passport").unwrap()
    }

    #[test]
    fn crown_and_chin_land_on_the_guides() {
        let m = Marks {
            crown: Pt::new(400.0, 200.0),
            chin: Pt::new(400.0, 800.0),
        };
        for spec in SPECS {
            let l = Layout::new(spec, &m, 300.0);
            let g = guides(spec, 300.0);
            let c = l.to_src(l.out_w as f32 / 2.0, g.crown);
            let n = l.to_src(l.out_w as f32 / 2.0, g.chin);
            assert!(c.dist(m.crown) < 0.01, "{} crown {c:?}", spec.id);
            assert!(n.dist(m.chin) < 0.01, "{} chin {n:?}", spec.id);
        }
    }

    #[test]
    fn tilt_is_straightened() {
        // Head leaning 10 degrees: the composed photo should still map the marks
        // to a vertical centre line.
        let a = 10f32.to_radians();
        let crown = Pt::new(500.0, 100.0);
        let chin = Pt::new(500.0 - 600.0 * a.sin(), 100.0 + 600.0 * a.cos());
        let m = Marks { crown, chin };
        assert!((m.tilt_deg() - 10.0).abs() < 0.01);
        let l = Layout::new(us(), &m, 300.0);
        let g = guides(us(), 300.0);
        assert!(l.to_src(300.0, g.chin).dist(chin) < 0.01);
    }

    #[test]
    fn compose_paints_the_head_where_the_rules_want_it() {
        // A synthetic "head": a dark disc on a white photo.
        let mut src = RgbImage::from_pixel(1000, 1200, Rgb([250, 250, 250]));
        let (cx, cy, r) = (500.0f32, 520.0f32, 260.0f32);
        for (x, y, p) in src.enumerate_pixels_mut() {
            if ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt() < r {
                *p = Rgb([60, 40, 30]);
            }
        }
        let m = Marks {
            crown: Pt::new(cx, cy - r),
            chin: Pt::new(cx, cy + r),
        };
        let out = compose(&src, us(), &m, 300.0);
        assert_eq!(out.image.dimensions(), (600, 600));
        assert!(out.outside < 0.001, "{}", out.outside);
        // Find the dark rows: their extent is the head height.
        let dark: Vec<u32> = (0..600)
            .filter(|&y| out.image.get_pixel(300, y)[0] < 128)
            .collect();
        let head_px = (dark.last().unwrap() - dark.first().unwrap() + 1) as f32;
        let head_mm = head_px / 300.0 * 25.4;
        assert!(
            head_mm > us().head_min_mm && head_mm < us().head_max_mm,
            "{head_mm}"
        );
    }

    #[test]
    fn photo_too_tight_reports_outside_area() {
        let src = RgbImage::from_pixel(400, 400, Rgb([200, 200, 200]));
        let m = Marks {
            crown: Pt::new(200.0, 10.0),
            chin: Pt::new(200.0, 390.0),
        };
        let out = compose(&src, us(), &m, 300.0);
        assert!(out.outside > 0.2);
    }

    #[test]
    fn clamp_keeps_marks_apart_and_inside() {
        let m = Marks {
            crown: Pt::new(-5.0, 50.0),
            chin: Pt::new(-5.0, 51.0),
        }
        .clamped(100, 100);
        assert!(m.head_len() >= 8.0);
        assert!(m.crown.x >= 0.0);
    }
}
