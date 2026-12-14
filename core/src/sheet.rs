//! Print sheets: as many copies as fit on common photo paper, with cut lines
//! and a ruler to check the printer didn't shrink anything.

use crate::spec::{mm_to_px, Spec, MM_PER_INCH};
use ab_glyph::{Font, FontRef, PxScale, ScaleFont};
use image::{imageops, Rgb, RgbImage};
use serde::{Deserialize, Serialize};

static FONT: &[u8] = include_bytes!("../assets/fonts/Fredoka-SemiBold.ttf");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Paper {
    /// 4 × 6 in: the cheap drugstore print size in the US.
    In4x6,
    In5x7,
    Letter,
    A4,
    /// 10 × 15 cm: the drugstore size outside the US.
    Cm10x15,
}

impl Paper {
    pub const ALL: [Paper; 5] = [
        Paper::In4x6,
        Paper::Cm10x15,
        Paper::In5x7,
        Paper::Letter,
        Paper::A4,
    ];
    /// Portrait size in millimetres.
    pub fn size_mm(self) -> (f32, f32) {
        match self {
            Paper::In4x6 => (4.0 * MM_PER_INCH, 6.0 * MM_PER_INCH),
            Paper::In5x7 => (5.0 * MM_PER_INCH, 7.0 * MM_PER_INCH),
            Paper::Letter => (8.5 * MM_PER_INCH, 11.0 * MM_PER_INCH),
            Paper::A4 => (210.0, 297.0),
            Paper::Cm10x15 => (100.0, 150.0),
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Paper::In4x6 => "4 × 6 in",
            Paper::In5x7 => "5 × 7 in",
            Paper::Letter => "Letter",
            Paper::A4 => "A4",
            Paper::Cm10x15 => "10 × 15 cm",
        }
    }
    /// Best paper for a country's photo shops.
    pub fn default_for(spec: &Spec) -> Paper {
        match spec.country {
            "US" | "CA" | "" => Paper::In4x6,
            _ => Paper::Cm10x15,
        }
    }
}

pub const MARGIN_MM: f32 = 4.0;
pub const GAP_MM: f32 = 3.0;
const RULER_MM: f32 = 9.0;

/// Where copies go on the page (all in millimetres from the top-left).
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub page_w: f32,
    pub page_h: f32,
    pub slots: Vec<(f32, f32)>,
    pub photo_w: f32,
    pub photo_h: f32,
    /// Top-left of the ruler strip, when there is room for it.
    pub ruler: Option<(f32, f32)>,
}

pub fn plan(spec: &Spec, paper: Paper, max_copies: usize) -> Plan {
    let (pw, ph) = paper.size_mm();
    let (w, h) = (spec.width_mm, spec.height_mm);
    let fit =
        |avail: f32, item: f32| ((avail + GAP_MM) / (item + GAP_MM)).floor().max(0.0) as usize;
    let best = [(pw, ph), (ph, pw)]
        .into_iter()
        .map(|(a, b)| {
            let cols = fit(a - 2.0 * MARGIN_MM, w);
            let rows = fit(b - 2.0 * MARGIN_MM - RULER_MM, h);
            (a, b, cols, rows)
        })
        .reduce(|a, b| if b.2 * b.3 > a.2 * a.3 { b } else { a })
        .unwrap();
    let (page_w, page_h, cols, rows) = best;
    let n = (cols * rows).min(max_copies.max(1));
    let used_rows = if cols == 0 { 0 } else { n.div_ceil(cols) };
    let used_cols = cols.min(n);
    let grid_w = used_cols as f32 * w + used_cols.saturating_sub(1) as f32 * GAP_MM;
    let grid_h = used_rows as f32 * h + used_rows.saturating_sub(1) as f32 * GAP_MM;
    let x0 = (page_w - grid_w) / 2.0;
    let y0 = ((page_h - RULER_MM) - grid_h) / 2.0;
    let mut slots = Vec::new();
    for i in 0..n {
        let (r, c) = (i / cols.max(1), i % cols.max(1));
        slots.push((x0 + c as f32 * (w + GAP_MM), y0 + r as f32 * (h + GAP_MM)));
    }
    let ruler_y = page_h - MARGIN_MM - RULER_MM + 1.0;
    Plan {
        page_w,
        page_h,
        slots,
        photo_w: w,
        photo_h: h,
        ruler: (page_w - 2.0 * MARGIN_MM >= 60.0).then_some((MARGIN_MM + 1.0, ruler_y)),
    }
}

/// Renders the sheet. `photo` must already be the photo at `dpi`.
/// `ruler_text` is the translated "print at 100%" note shown by the ruler.
pub fn render(plan: &Plan, photo: &RgbImage, dpi: f32, ruler_text: &str) -> RgbImage {
    let px = |mm: f32| mm_to_px(mm, dpi);
    let mut page = RgbImage::from_pixel(px(plan.page_w), px(plan.page_h), Rgb([255, 255, 255]));
    let (pw, ph) = (px(plan.photo_w), px(plan.photo_h));
    let photo = if photo.dimensions() != (pw, ph) {
        imageops::resize(photo, pw, ph, imageops::FilterType::Lanczos3)
    } else {
        photo.clone()
    };
    let cut = Rgb([190, 190, 190]);
    for &(x, y) in &plan.slots {
        let (xp, yp) = (px(x), px(y));
        imageops::replace(&mut page, &photo, xp as i64, yp as i64);
        // Thin cut lines just outside the photo.
        let t = (dpi / 300.0).round().max(1.0) as u32;
        rect_outline(
            &mut page,
            xp.saturating_sub(t),
            yp.saturating_sub(t),
            pw + 2 * t,
            ph + 2 * t,
            t,
            cut,
        );
    }
    if let Some((rx, ry)) = plan.ruler {
        draw_ruler(&mut page, px(rx), px(ry), dpi, ruler_text);
    }
    page
}

fn rect_outline(img: &mut RgbImage, x: u32, y: u32, w: u32, h: u32, t: u32, c: Rgb<u8>) {
    fill(img, x, y, w, t, c);
    fill(img, x, y + h.saturating_sub(t), w, t, c);
    fill(img, x, y, t, h, c);
    fill(img, x + w.saturating_sub(t), y, t, h, c);
}

fn fill(img: &mut RgbImage, x: u32, y: u32, w: u32, h: u32, c: Rgb<u8>) {
    for yy in y..(y + h).min(img.height()) {
        for xx in x..(x + w).min(img.width()) {
            img.put_pixel(xx, yy, c);
        }
    }
}

/// A 1-inch bar and a 25 mm bar with ticks, plus the note.
fn draw_ruler(img: &mut RgbImage, x: u32, y: u32, dpi: f32, text: &str) {
    let ink = Rgb([70, 70, 80]);
    let t = (dpi / 300.0 * 2.0).round().max(1.0) as u32;
    let inch = mm_to_px(MM_PER_INCH, dpi);
    let mm25 = mm_to_px(25.0, dpi);
    let tick = mm_to_px(1.6, dpi);
    // 1 inch bar
    fill(img, x, y + tick, inch, t, ink);
    fill(img, x, y, t, tick * 2, ink);
    fill(img, x + inch - t, y, t, tick * 2, ink);
    // 25 mm bar below
    let y2 = y + tick * 3;
    fill(img, x, y2 + tick, mm25, t, ink);
    fill(img, x, y2, t, tick * 2, ink);
    fill(img, x + mm25 - t, y2, t, tick * 2, ink);
    for i in 1..5 {
        let xi = x + mm_to_px(5.0 * i as f32, dpi);
        fill(img, xi, y2 + tick / 2, t.max(1), tick, ink);
    }
    let size = mm_to_px(2.4, dpi) as f32;
    draw_text(img, x + inch + mm_to_px(2.0, dpi), y, size, "1 in", ink);
    draw_text(img, x + inch + mm_to_px(2.0, dpi), y2, size, "25 mm", ink);
    // The note shrinks (down to a readable minimum) to fit beside the ruler.
    let nx = x + inch + mm_to_px(14.0, dpi);
    let room = img.width().saturating_sub(nx + x) as f32;
    let mut note = size;
    let min = mm_to_px(1.5, dpi) as f32;
    while note > min && text_width(text, note) > room {
        note *= 0.92;
    }
    draw_text(img, nx, y, note, text, ink);
}

/// Width of one line of text in pixels.
pub fn text_width(text: &str, size: f32) -> f32 {
    let Ok(font) = FontRef::try_from_slice(FONT) else {
        return 0.0;
    };
    let scaled = font.as_scaled(PxScale::from(size));
    text.chars()
        .map(|c| scaled.h_advance(scaled.glyph_id(c)))
        .sum()
}

/// Draws one line of text (clipped to the image).
pub fn draw_text(img: &mut RgbImage, x: u32, y: u32, size: f32, text: &str, color: Rgb<u8>) {
    let Ok(font) = FontRef::try_from_slice(FONT) else {
        return;
    };
    let scaled = font.as_scaled(PxScale::from(size));
    let mut caret = x as f32;
    let base = y as f32 + scaled.ascent();
    let mut last = None;
    for ch in text.chars() {
        let id = scaled.glyph_id(ch);
        if let Some(prev) = last {
            caret += scaled.kern(prev, id);
        }
        let glyph = id.with_scale_and_position(PxScale::from(size), ab_glyph::point(caret, base));
        caret += scaled.h_advance(id);
        last = Some(id);
        if let Some(outline) = font.outline_glyph(glyph) {
            let b = outline.px_bounds();
            outline.draw(|gx, gy, cov| {
                let px = b.min.x as i64 + gx as i64;
                let py = b.min.y as i64 + gy as i64;
                if px >= 0 && py >= 0 && (px as u32) < img.width() && (py as u32) < img.height() {
                    let p = img.get_pixel_mut(px as u32, py as u32);
                    for i in 0..3 {
                        p[i] = (p[i] as f32 * (1.0 - cov) + color[i] as f32 * cov) as u8;
                    }
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spec::SPECS;

    #[test]
    fn four_by_six_holds_two_us_photos_and_more_small_ones() {
        let us = Spec::by_id("us-passport").unwrap();
        let p = plan(us, Paper::In4x6, 99);
        assert_eq!(p.slots.len(), 2);
        let uk = Spec::by_id("uk-passport").unwrap();
        assert!(plan(uk, Paper::Cm10x15, 99).slots.len() >= 4);
        assert!(plan(us, Paper::Letter, 99).slots.len() >= 12);
    }

    #[test]
    fn copies_never_overlap_or_leave_the_page() {
        for spec in SPECS {
            for paper in Paper::ALL {
                let p = plan(spec, paper, 99);
                assert!(!p.slots.is_empty(), "{} on {:?}", spec.id, paper);
                for (i, &(x, y)) in p.slots.iter().enumerate() {
                    assert!(x >= MARGIN_MM - 0.01 && y >= MARGIN_MM - 0.01);
                    assert!(x + p.photo_w <= p.page_w - MARGIN_MM + 0.01);
                    assert!(y + p.photo_h <= p.page_h + 0.01);
                    for &(x2, y2) in &p.slots[i + 1..] {
                        let apart = (x2 - x).abs() >= p.photo_w || (y2 - y).abs() >= p.photo_h;
                        assert!(apart);
                    }
                }
            }
        }
    }

    #[test]
    fn rendered_sheet_is_exact_size() {
        let us = Spec::by_id("us-passport").unwrap();
        let p = plan(us, Paper::In4x6, 2);
        let photo = RgbImage::from_pixel(600, 600, Rgb([10, 200, 10]));
        let page = render(&p, &photo, 300.0, "Print at 100%");
        assert_eq!(page.dimensions(), (1200, 1800));
        let (x, y) = p.slots[0];
        let c = page.get_pixel(mm_to_px(x + 10.0, 300.0), mm_to_px(y + 10.0, 300.0));
        assert_eq!(c.0, [10, 200, 10]);
    }
}
