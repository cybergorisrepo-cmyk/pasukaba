//! Pasukaba core: free, offline passport and ID photos.
//! Copyright (C) 2026 KoolHippo LLC. Licensed under the Apache License 2.0.
//!
//! The flow: load a photo ([`load`]), find the face ([`detect`]), let the
//! person adjust two marks (top of head, chin), then [`geom::compose`] makes a
//! photo of the exact size, [`checks`] gives friendly hints, and [`export`]
//! writes a digital photo or a print sheet. Photos never leave the device.

pub mod checks;
#[cfg(feature = "detect")]
pub mod detect;
pub mod export;
pub mod geom;
pub mod load;
pub mod pdf;
pub mod sheet;
pub mod spec;

pub use checks::{Check, CheckId, Level};
pub use geom::{Marks, Pt};
pub use sheet::Paper;
pub use spec::{Spec, SPECS};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
