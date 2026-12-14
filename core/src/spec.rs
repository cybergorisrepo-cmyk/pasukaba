//! Photo sizes for passports, visas and IDs.
//!
//! Numbers come from each government's published photo rules (links in
//! `rules_url`). Rules change: the app always tells people to check the official
//! page before they print or upload. Sizes are in millimetres.

use serde::{Deserialize, Serialize};

/// Digital-upload limits for documents that are applied for online.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Digital {
    /// Smallest allowed width in pixels.
    pub min_w: u32,
    /// Largest allowed width in pixels (0 = no limit).
    pub max_w: u32,
    /// Largest file size in bytes (0 = no limit).
    pub max_bytes: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Spec {
    /// Stable id, used in settings files and tests.
    pub id: &'static str,
    /// English display name (the desktop and Android apps translate these).
    pub name: &'static str,
    /// Two-letter country code, or "" for generic sizes.
    pub country: &'static str,
    pub width_mm: f32,
    pub height_mm: f32,
    /// Allowed head height (bottom of chin to top of head, hair included).
    pub head_min_mm: f32,
    pub head_max_mm: f32,
    /// Allowed eye height measured up from the bottom edge, when the rules give one.
    pub eyes_from_bottom_mm: Option<(f32, f32)>,
    pub digital: Option<Digital>,
    pub rules_url: &'static str,
}

impl Spec {
    /// Head height we aim for: the middle of the allowed range.
    pub fn head_target_mm(&self) -> f32 {
        (self.head_min_mm + self.head_max_mm) / 2.0
    }
    /// Gap between the top of the head and the top edge.
    ///
    /// Where the rules give an eye-height band we place the eyes in its middle
    /// (eyes sit about 45% of the way down from the top of the head); otherwise we
    /// leave 30% of the spare height above the head, the usual studio framing.
    pub fn crown_top_mm(&self) -> f32 {
        let head = self.head_target_mm();
        match self.eyes_from_bottom_mm {
            Some((lo, hi)) => {
                let eyes_from_top = self.height_mm - (lo + hi) / 2.0;
                (eyes_from_top - EYE_FRACTION * head).max(0.5)
            }
            None => ((self.height_mm - head) * 0.3).max(0.5),
        }
    }
    /// Output size in pixels at `dpi`.
    pub fn pixels(&self, dpi: f32) -> (u32, u32) {
        (mm_to_px(self.width_mm, dpi), mm_to_px(self.height_mm, dpi))
    }
    pub fn by_id(id: &str) -> Option<&'static Spec> {
        SPECS.iter().find(|s| s.id == id)
    }
}

/// Where the eyes sit between the top of the head (0) and the chin (1).
pub const EYE_FRACTION: f32 = 0.45;

pub const MM_PER_INCH: f32 = 25.4;

pub fn mm_to_px(mm: f32, dpi: f32) -> u32 {
    (mm / MM_PER_INCH * dpi).round().max(1.0) as u32
}

const INCH: f32 = MM_PER_INCH;

/// Every preset, in the order the apps show them.
pub const SPECS: &[Spec] = &[
    Spec {
        id: "us-passport",
        name: "U.S. passport (2 × 2 in)",
        country: "US",
        width_mm: 2.0 * INCH,
        height_mm: 2.0 * INCH,
        head_min_mm: 1.0 * INCH,
        head_max_mm: 1.375 * INCH,
        eyes_from_bottom_mm: Some((1.125 * INCH, 1.375 * INCH)),
        digital: Some(Digital {
            min_w: 600,
            max_w: 1200,
            max_bytes: 10_000_000,
        }),
        rules_url: "https://travel.state.gov/content/travel/en/passports/how-apply/photos.html",
    },
    Spec {
        id: "us-visa",
        name: "U.S. visa (2 × 2 in)",
        country: "US",
        width_mm: 2.0 * INCH,
        height_mm: 2.0 * INCH,
        head_min_mm: 1.0 * INCH,
        head_max_mm: 1.375 * INCH,
        eyes_from_bottom_mm: Some((1.125 * INCH, 1.375 * INCH)),
        digital: Some(Digital {
            min_w: 600,
            max_w: 1200,
            max_bytes: 240 * 1024,
        }),
        rules_url: "https://travel.state.gov/content/travel/en/us-visas/visa-information-resources/photos.html",
    },
    Spec {
        id: "ca-passport",
        name: "Canada passport (50 × 70 mm)",
        country: "CA",
        width_mm: 50.0,
        height_mm: 70.0,
        head_min_mm: 31.0,
        head_max_mm: 36.0,
        eyes_from_bottom_mm: None,
        digital: None,
        rules_url: "https://www.canada.ca/en/immigration-refugees-citizenship/services/canadian-passports/photos.html",
    },
    Spec {
        id: "uk-passport",
        name: "UK passport (35 × 45 mm)",
        country: "GB",
        width_mm: 35.0,
        height_mm: 45.0,
        head_min_mm: 29.0,
        head_max_mm: 34.0,
        eyes_from_bottom_mm: None,
        digital: Some(Digital {
            min_w: 600,
            max_w: 0,
            max_bytes: 10_000_000,
        }),
        rules_url: "https://www.gov.uk/photos-for-passports",
    },
    Spec {
        id: "eu-schengen",
        name: "EU / Schengen (35 × 45 mm)",
        country: "EU",
        width_mm: 35.0,
        height_mm: 45.0,
        head_min_mm: 32.0,
        head_max_mm: 36.0,
        eyes_from_bottom_mm: None,
        digital: None,
        rules_url: "https://www.icao.int/Security/FAL/TRIP/Pages/Publications.aspx",
    },
    Spec {
        id: "au-passport",
        name: "Australia passport (35 × 45 mm)",
        country: "AU",
        width_mm: 35.0,
        height_mm: 45.0,
        head_min_mm: 32.0,
        head_max_mm: 36.0,
        eyes_from_bottom_mm: None,
        digital: None,
        rules_url: "https://www.passports.gov.au/getting-passport-how-it-works/photo-guidelines",
    },
    Spec {
        id: "jp-passport",
        name: "Japan passport (35 × 45 mm)",
        country: "JP",
        width_mm: 35.0,
        height_mm: 45.0,
        head_min_mm: 32.0,
        head_max_mm: 36.0,
        eyes_from_bottom_mm: None,
        digital: None,
        rules_url: "https://www.mofa.go.jp/mofaj/toko/passport/ic_photo.html",
    },
    Spec {
        id: "cn-visa",
        name: "China visa (33 × 48 mm)",
        country: "CN",
        width_mm: 33.0,
        height_mm: 48.0,
        head_min_mm: 28.0,
        head_max_mm: 33.0,
        eyes_from_bottom_mm: None,
        digital: None,
        rules_url: "https://www.visaforchina.cn/",
    },
    Spec {
        id: "id-35x45",
        name: "Other ID photo (35 × 45 mm)",
        country: "",
        width_mm: 35.0,
        height_mm: 45.0,
        head_min_mm: 32.0,
        head_max_mm: 36.0,
        eyes_from_bottom_mm: None,
        digital: None,
        rules_url: "",
    },
    Spec {
        id: "id-2x2",
        name: "Other ID photo (2 × 2 in)",
        country: "",
        width_mm: 2.0 * INCH,
        height_mm: 2.0 * INCH,
        head_min_mm: 1.0 * INCH,
        head_max_mm: 1.375 * INCH,
        eyes_from_bottom_mm: None,
        digital: None,
        rules_url: "",
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique_and_sizes_sane() {
        for (i, s) in SPECS.iter().enumerate() {
            assert!(
                SPECS[i + 1..].iter().all(|o| o.id != s.id),
                "duplicate {}",
                s.id
            );
            assert!(s.head_min_mm < s.head_max_mm);
            assert!(s.head_max_mm < s.height_mm);
            let top = s.crown_top_mm();
            assert!(
                top > 0.0 && top + s.head_target_mm() < s.height_mm,
                "{}",
                s.id
            );
        }
    }

    #[test]
    fn us_eyes_land_inside_the_allowed_band() {
        let s = Spec::by_id("us-passport").unwrap();
        let eyes_from_top = s.crown_top_mm() + EYE_FRACTION * s.head_target_mm();
        let from_bottom = s.height_mm - eyes_from_top;
        let (lo, hi) = s.eyes_from_bottom_mm.unwrap();
        assert!(from_bottom > lo && from_bottom < hi, "{from_bottom}");
        assert_eq!(s.pixels(300.0), (600, 600));
    }
}
