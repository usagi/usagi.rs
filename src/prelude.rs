//! Unified ergonomic prelude re-exporting core USAGI.NETWORK traits, types, math helpers,
//! and any enabled sibling micro-crates.
//!
//! ```rust
//! use usagi::prelude::*;
//!
//! let v = "  123  ".trimmed_non_empty().unwrap().pipe(|s| s.parse::<i32>().unwrap());
//! assert_eq!(clamp(v, 0, 100), 100);
//! ```

#[cfg(feature = "alloc")]
#[cfg_attr(docsrs, doc(cfg(feature = "alloc")))]
pub use crate::nd::Grid2;
pub use crate::{
	coords::{Axis3, CoordFrame3, SignedAxis3},
	math::{approx_eq, clamp, clamp_f64, clamp01, inverse_lerp, lerp, remap, smoothstep},
	nd::{Grid2Mut, Grid2Ref, SliceDimensionShift},
	sugar::{Pipe, Tap},
	text::StrExt,
};
#[cfg(feature = "std")]
#[cfg_attr(docsrs, doc(cfg(feature = "std")))]
pub use crate::{
	math::{OneEuroFilter, exp_decay_lerp},
	sync::CancelLatch,
};

#[cfg(feature = "arithmetic-sign")]
#[cfg_attr(docsrs, doc(cfg(feature = "arithmetic-sign")))]
pub use arithmetic_sign::{ArithmeticSignError, Sign};

#[cfg(feature = "drop-ok")]
#[cfg_attr(docsrs, doc(cfg(feature = "drop-ok")))]
pub use drop_ok::DropOk;

#[cfg(feature = "drop-some")]
#[cfg_attr(docsrs, doc(cfg(feature = "drop-some")))]
pub use drop_some::DropSome;

#[cfg(feature = "lonlat")]
#[cfg_attr(docsrs, doc(cfg(feature = "lonlat")))]
pub use lonlat::{LonLat, LonLatAlt};

#[cfg(feature = "si-unit-prefix")]
#[cfg_attr(docsrs, doc(cfg(feature = "si-unit-prefix")))]
pub use si_unit_prefix::SiUnitPrefix;

#[cfg(all(feature = "strip-bom", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(all(feature = "strip-bom", feature = "alloc"))))]
pub use strip_bom::StripBomMut;
#[cfg(feature = "strip-bom")]
#[cfg_attr(docsrs, doc(cfg(feature = "strip-bom")))]
pub use strip_bom::{StripBom, StripBomOwned};

#[cfg(feature = "to-unit")]
#[cfg_attr(docsrs, doc(cfg(feature = "to-unit")))]
pub use to_unit::ToUnit;

#[cfg(feature = "write-to-file")]
#[cfg_attr(docsrs, doc(cfg(feature = "write-to-file")))]
pub use write_to_file::WriteToFile;
