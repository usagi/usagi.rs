//! Spherical Web Mercator (`EPSG:3857`) slippy-map tile and pixel projection utilities.
//!
//! Integer tile/pixel hierarchy helpers (`pixels_in_arris`, `tiles_in_arris`, `pixel_to_tile`,
//! `to_lower_tile`, `to_upper_tiles`) are available in bare `#![no_std]` builds; trigonometric
//! coordinate projections (`angle_to_pixel`, `angle_to_tile`, `pixel_to_angle`, `meters_per_pixel`)
//! are enabled by the default `std` feature.

#[cfg(feature = "std")]
use crate::{
	math::{clamp_f64, wrap_degrees_signed},
	wgs84,
};

/// Web Mercator (`EPSG:3857`) projection constants.
pub mod consts {
	use crate::wgs84;

	/// Standard slippy-map tile edge resolution in pixels (`256`).
	pub const PIXELS_IN_TILE_ARRIS: u64 = 256;

	/// Maximum latitude ($\arctan(\sinh(\pi)) \approx 85.05112878^\circ$) where the square Web Mercator map terminates.
	pub const CRITICAL_LATITUDE: f64 = 85.051_128_779_806_6;

	/// Projected Web Mercator half-span $\pi a$ in meters (`20,037,508.342_789_244` m, `EPSG:3857` `X/Y` bound).
	pub const PROJECTED_HALF_SPAN_IN_METERS: f64 = core::f64::consts::PI * wgs84::consts::MAJOR_RADIUS_IN_METER;

	/// Ellipsoidal WGS 84 meridian arc distance from the equator (`0°`) to [`CRITICAL_LATITUDE`] in meters.
	pub const CRITICAL_LATITUDE_IN_METERS: f64 = 9_449_049.335_389_04;

	/// Maximum supported zoom level (`55`, since `256 << 55` fits cleanly in `u64` and `f64`'s 53-bit mantissa covers up to `45`).
	pub const MAX_LEVEL_OF_DETAIL: u8 = 55;
}

/// Returns the number of tiles along one map edge (`2^level_of_detail`) at `level_of_detail` (clamped to `0..=55`).
#[inline]
#[must_use]
pub const fn tiles_in_arris(level_of_detail: u8) -> u64 {
	let lod = if level_of_detail > consts::MAX_LEVEL_OF_DETAIL {
		consts::MAX_LEVEL_OF_DETAIL
	} else {
		level_of_detail
	};
	1_u64 << lod
}

/// Returns the total pixel count along one map edge (`256 * 2^level_of_detail`) at `level_of_detail` (clamped to `0..=55`).
#[inline]
#[must_use]
pub const fn pixels_in_arris(level_of_detail: u8) -> u64 {
	let lod = if level_of_detail > consts::MAX_LEVEL_OF_DETAIL {
		consts::MAX_LEVEL_OF_DETAIL
	} else {
		level_of_detail
	};
	consts::PIXELS_IN_TILE_ARRIS << lod
}

/// Converts global pixel coordinates `(x, y)` to slippy-map tile coordinates `(tx, ty)`.
#[inline]
#[must_use]
pub const fn pixel_to_tile(x: u64, y: u64) -> (u64, u64) {
	(x / consts::PIXELS_IN_TILE_ARRIS, y / consts::PIXELS_IN_TILE_ARRIS)
}

/// Returns the parent tile `(x / 2, y / 2)` at `level_of_detail - 1`.
#[inline]
#[must_use]
pub const fn to_lower_tile(x: u64, y: u64) -> (u64, u64) {
	(x >> 1, y >> 1)
}

/// Returns the 4 child tiles `[(2x, 2y), (2x + 1, 2y), (2x, 2y + 1), (2x + 1, 2y + 1)]` at `level_of_detail + 1`.
#[inline]
#[must_use]
pub const fn to_upper_tiles(x: u64, y: u64) -> [(u64, u64); 4] {
	let sx = x << 1;
	let sy = y << 1;
	[(sx, sy), (sx + 1, sy), (sx, sy + 1), (sx + 1, sy + 1)]
}

/// Ground resolution in meters per pixel (`m/px`) at `latitude` (in degrees) and `level_of_detail`.
#[cfg(feature = "std")]
#[cfg_attr(docsrs, doc(cfg(feature = "std")))]
#[inline]
#[must_use]
pub fn meters_per_pixel(latitude: f64, level_of_detail: u8) -> f64 {
	let clamped_lat = clamp_f64(latitude, -consts::CRITICAL_LATITUDE, consts::CRITICAL_LATITUDE);
	let map_px = 256.0 * f64::from(level_of_detail).exp2();
	clamped_lat.to_radians().cos() * wgs84::consts::EQUATOR_LENGTH_IN_METER / map_px
}

/// Projects `(longitude, latitude)` (in degrees) to sub-pixel global Web Mercator coordinates `(px, py)`
/// in `[0.0, 256 * 2^level_of_detail]`.
///
/// Latitude is safely clamped to `[-CRITICAL_LATITUDE, CRITICAL_LATITUDE]` so polar inputs never diverge.
#[cfg(feature = "std")]
#[cfg_attr(docsrs, doc(cfg(feature = "std")))]
#[inline]
#[must_use]
pub fn angle_to_pixel_f64(longitude: f64, latitude: f64, level_of_detail: u8) -> (f64, f64) {
	let lon = if (-180.0..=180.0).contains(&longitude) {
		longitude
	} else {
		wrap_degrees_signed(longitude)
	};
	let lat = clamp_f64(latitude, -consts::CRITICAL_LATITUDE, consts::CRITICAL_LATITUDE);

	let x_norm = (lon + 180.0) / 360.0;
	let sin_lat = lat.to_radians().sin();
	let y_norm = 0.5 - ((1.0 + sin_lat) / (1.0 - sin_lat)).ln() / (4.0 * core::f64::consts::PI);

	#[allow(clippy::cast_precision_loss)]
	let span = pixels_in_arris(level_of_detail) as f64;
	(clamp_f64(x_norm * span, 0.0, span), clamp_f64(y_norm * span, 0.0, span))
}

/// Projects `(longitude, latitude)` (in degrees) to integer global pixel coordinates `(px, py)`
/// clamped to `0 .. pixels_in_arris(level_of_detail)`.
#[cfg(feature = "std")]
#[cfg_attr(docsrs, doc(cfg(feature = "std")))]
#[inline]
#[must_use]
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss)]
pub fn angle_to_pixel(longitude: f64, latitude: f64, level_of_detail: u8) -> (u64, u64) {
	let max_px = pixels_in_arris(level_of_detail).saturating_sub(1);
	let (fx, fy) = angle_to_pixel_f64(longitude, latitude, level_of_detail);
	if !fx.is_finite() || !fy.is_finite() {
		return (0, 0);
	}
	((fx.floor() as u64).min(max_px), (fy.floor() as u64).min(max_px))
}

/// Projects `(longitude, latitude)` (in degrees) to slippy-map tile coordinates `(tx, ty)`
/// clamped to `0 .. tiles_in_arris(level_of_detail)`.
#[cfg(feature = "std")]
#[cfg_attr(docsrs, doc(cfg(feature = "std")))]
#[inline]
#[must_use]
pub fn angle_to_tile(longitude: f64, latitude: f64, level_of_detail: u8) -> (u64, u64) {
	let (px, py) = angle_to_pixel(longitude, latitude, level_of_detail);
	pixel_to_tile(px, py)
}

/// Unprojects sub-pixel global Web Mercator coordinates `(x, y)` back to `(longitude, latitude)` in degrees.
#[cfg(feature = "std")]
#[cfg_attr(docsrs, doc(cfg(feature = "std")))]
#[inline]
#[must_use]
#[allow(clippy::cast_precision_loss)]
pub fn pixel_to_angle_f64(x: f64, y: f64, level_of_detail: u8) -> (f64, f64) {
	let span = pixels_in_arris(level_of_detail) as f64;
	let nx = clamp_f64(x, 0.0, span) / span - 0.5;
	let ny = 0.5 - clamp_f64(y, 0.0, span) / span;
	let lon = 360.0 * nx;
	let lat = 90.0 - 360.0 * (-ny * 2.0 * core::f64::consts::PI).exp().atan() / core::f64::consts::PI;
	(lon, lat)
}

/// Unprojects integer global pixel coordinates `(x, y)` back to `(longitude, latitude)` in degrees.
#[cfg(feature = "std")]
#[cfg_attr(docsrs, doc(cfg(feature = "std")))]
#[inline]
#[must_use]
#[allow(clippy::cast_precision_loss)]
pub fn pixel_to_angle(x: u64, y: u64, level_of_detail: u8) -> (f64, f64) {
	pixel_to_angle_f64(x as f64, y as f64, level_of_detail)
}
