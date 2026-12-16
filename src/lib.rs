//! Common `#![no_std]` / `std` algorithms, ergonomic patterns, and optional ecosystem prelude facade
//! distilled from **USAGI.NETWORK** open-source Rust projects.
//!
//! By default (`default = ["std"]`), `usagi` compiles with **zero external dependencies** and
//! `#![forbid(unsafe_code)]`. Disable default features (`default-features = false`) for bare `#![no_std]`
//! environments (optionally enabling `alloc`), or enable `sugars` / `full` to re-export sibling
//! USAGI.NETWORK micro-crates under one unified [`prelude`].
//!
//! ## Core Modules (Zero External Dependencies)
//!
//! - [`sugar`]: Postfix pipeline ([`Pipe::pipe`](sugar::Pipe::pipe)) and side-effect / in-place mutation
//!   ([`Tap::tap`](sugar::Tap::tap), [`Tap::tap_mut`](sugar::Tap::tap_mut)) combinators.
//! - [`text`]: String hygiene ([`StrExt::trimmed_non_empty`](text::StrExt::trimmed_non_empty)), const-generic
//!   fixed-arity splitting ([`split_n_optional`](text::split_n_optional), [`split_n_trimmed`](text::split_n_trimmed)),
//!   Japanese/CJK interstitial space normalization ([`normalize_interstitial_cjk_spaces`](text::normalize_interstitial_cjk_spaces)),
//!   and cross-platform Windows/POSIX filename sanitization ([`sanitize_filename`](text::sanitize_filename)).
//! - [`nd`]: Safe (`unsafe`-free) const-generic slice/vector dimension shifting (`[T] <-> [[T; N]]` via
//!   [`SliceDimensionShift`](nd::SliceDimensionShift), [`vec_into_arrays`](nd::vec_into_arrays),
//!   [`vec_flatten_arrays`](nd::vec_flatten_arrays)) and contiguous row-major 2D grids
//!   ([`Grid2`](nd::Grid2), [`Grid2Ref`](nd::Grid2Ref), [`Grid2Mut`](nd::Grid2Mut)).
//! - [`coords`]: `const fn` 3D orthogonal coordinate-frame descriptors ([`CoordFrame3`](coords::CoordFrame3))
//!   converting losslessly between OpenGL/WebGL, glTF/VRM, Unity/VMC, Blender/CAD, GIS ENU, GIS NED, and Unreal.
//! - [`math`]: `clamp`, `lerp`, `inverse_lerp`, `remap`, `smoothstep`, `approx_eq`, degree wrapping,
//!   frame-rate-independent [`exp_decay_lerp`](math::exp_decay_lerp), and the adaptive [`OneEuroFilter`](math::OneEuroFilter).
//! - [`wgs84`] & [`web_mercator`]: Exact NGA WGS 84 ellipsoid constants, Haversine great-circle distance, and
//!   overflow-safe `u64` / sub-pixel `f64` slippy-map tile/pixel projections.
//! - [`default`]: `serde`-compatible `bool_true`, `bool_false`, `is_false`, `is_true`, and `is_default` helpers.
//! - [`env`](mod@env) *(feature `std`)*: Blank-safe `var_non_empty`, `var_or_fallback`, and `var_bool`.
//! - [`fs`] *(feature `std`)*: Path-traversal-guarded `validate_safe_relative_path` and `resolve_confined_path`.
//! - [`sync`] *(feature `std`)*: Runtime-agnostic, first-reason-winning idempotent [`CancelLatch`](sync::CancelLatch).
//!
//! ## Quick Start
//!
//! ```rust
//! use usagi::{coords::CoordFrame3, prelude::*, text::split_n_trimmed};
//!
//! // Postfix pipeline & string hygiene
//! let port: u16 = "  8080 \n"
//!     .trimmed_non_empty()
//!     .unwrap()
//!     .pipe(|s| s.parse().unwrap());
//! assert_eq!(port, 8080);
//!
//! // Const-generic optional splitting
//! let [host, Some(port_str), path] = split_n_trimmed::<3>("localhost : 8080", ":") else {
//!     unreachable!()
//! };
//! assert_eq!((host, port_str, path), (Some("localhost"), "8080", None));
//!
//! // Safe const-generic slice dimension shifting (`&[f64]` -> `&[[f64; 3]]`)
//! let flat = [10.0, 20.0, 5.0, -1.0, -2.0, 3.0];
//! let pts = flat.try_as_arrays::<3>().unwrap();
//! assert_eq!(CoordFrame3::GIS_ENU.convert_to(CoordFrame3::UNITY_Y_UP_LH, pts[0]), [10.0, 5.0, 20.0]);
//! ```

#![no_std]
#![forbid(unsafe_code)]
#![cfg_attr(docsrs, feature(doc_cfg))]

#[cfg(feature = "alloc")]
extern crate alloc;

#[cfg(feature = "std")]
extern crate std;

pub mod coords;
pub mod default;
#[cfg(feature = "std")]
#[cfg_attr(docsrs, doc(cfg(feature = "std")))]
pub mod env;
#[cfg(feature = "std")]
#[cfg_attr(docsrs, doc(cfg(feature = "std")))]
pub mod fs;
pub mod math;
pub mod nd;
pub mod prelude;
pub mod sugar;
#[cfg(feature = "std")]
#[cfg_attr(docsrs, doc(cfg(feature = "std")))]
pub mod sync;
pub mod text;
pub mod web_mercator;
pub mod wgs84;

#[cfg(feature = "arithmetic-sign")]
#[cfg_attr(docsrs, doc(cfg(feature = "arithmetic-sign")))]
pub use arithmetic_sign;

#[cfg(feature = "drop-ok")]
#[cfg_attr(docsrs, doc(cfg(feature = "drop-ok")))]
pub use drop_ok;

#[cfg(feature = "drop-some")]
#[cfg_attr(docsrs, doc(cfg(feature = "drop-some")))]
pub use drop_some;

#[cfg(feature = "lonlat")]
#[cfg_attr(docsrs, doc(cfg(feature = "lonlat")))]
pub use lonlat;

#[cfg(feature = "retrieve")]
#[cfg_attr(docsrs, doc(cfg(feature = "retrieve")))]
pub use retrieve;

#[cfg(feature = "si-unit-prefix")]
#[cfg_attr(docsrs, doc(cfg(feature = "si-unit-prefix")))]
pub use si_unit_prefix;

#[cfg(feature = "strip-bom")]
#[cfg_attr(docsrs, doc(cfg(feature = "strip-bom")))]
pub use strip_bom;

#[cfg(feature = "tia")]
#[cfg_attr(docsrs, doc(cfg(feature = "tia")))]
pub use tia;

#[cfg(feature = "to-unit")]
#[cfg_attr(docsrs, doc(cfg(feature = "to-unit")))]
pub use to_unit;

#[cfg(feature = "write-to-file")]
#[cfg_attr(docsrs, doc(cfg(feature = "write-to-file")))]
pub use write_to_file;
