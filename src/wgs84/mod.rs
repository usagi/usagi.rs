//! World Geodetic System 1984 (WGS 84 / `NGA.STND.0036_1.0.0_WGS84`) reference ellipsoid constants
//! and great-circle distance helpers.

/// Defining and derived WGS 84 reference ellipsoid constants.
pub mod consts {
	/// Inverse flattening $1 / f$ (exact WGS 84 defining parameter).
	pub const INVERSE_FLATTENING: f64 = 298.257_223_563;

	/// Ellipsoidal flattening $f = (a - b) / a$.
	pub const FLATTENING: f64 = 1.0 / INVERSE_FLATTENING;

	/// Equatorial semi-major radius $a$ in meters (exact WGS 84 defining parameter: `6,378,137.0` m).
	pub const MAJOR_RADIUS_IN_METER: f64 = 6_378_137.0;

	/// Polar semi-minor radius $b = a(1 - f)$ in meters (`6,356,752.314_245_179` m).
	pub const MINOR_RADIUS_IN_METER: f64 = (1.0 - FLATTENING) * MAJOR_RADIUS_IN_METER;

	/// IUGG arithmetic mean radius $(2a + b) / 3$ in meters (`6,371,008.771_415_059` m).
	pub const MEAN_RADIUS_IN_METER: f64 = (2.0 * MAJOR_RADIUS_IN_METER + MINOR_RADIUS_IN_METER) / 3.0;

	/// Equatorial circumference $2 \pi a$ in meters (`40,075,016.685_578_49` m).
	pub const EQUATOR_LENGTH_IN_METER: f64 = MAJOR_RADIUS_IN_METER * 2.0 * core::f64::consts::PI;

	/// Square of the first eccentricity $e^2 = f(2 - f) = (a^2 - b^2) / a^2$.
	pub const FIRST_ECCENTRICITY_SQUARED: f64 = FLATTENING * (2.0 - FLATTENING);

	/// Square of the second eccentricity $e'^2 = e^2 / (1 - e^2) = (a^2 - b^2) / b^2$.
	pub const SECOND_ECCENTRICITY_SQUARED: f64 = FIRST_ECCENTRICITY_SQUARED / (1.0 - FIRST_ECCENTRICITY_SQUARED);

	/// Meridian quadrant arc length from equator (`0°`) to pole (`90°`) on the WGS 84 ellipsoid in meters.
	pub const MERIDIAN_QUADRANT_IN_METER: f64 = 10_001_965.729_312_722;

	/// Maximum meridian distance from equator to pole in meters (alias of [`MERIDIAN_QUADRANT_IN_METER`]).
	pub const LATITUDE_MAX_IN_METER: f64 = MERIDIAN_QUADRANT_IN_METER;
}

/// Computes the spherical great-circle Haversine distance in meters between `(lon1_deg, lat1_deg)`
/// and `(lon2_deg, lat2_deg)` using the IUGG WGS 84 mean Earth radius ([`consts::MEAN_RADIUS_IN_METER`]).
#[cfg(feature = "std")]
#[cfg_attr(docsrs, doc(cfg(feature = "std")))]
#[must_use]
pub fn haversine_distance_m(lon1_deg: f64, lat1_deg: f64, lon2_deg: f64, lat2_deg: f64) -> f64 {
	let lat1 = lat1_deg.to_radians();
	let lat2 = lat2_deg.to_radians();
	let dlat = (lat2_deg - lat1_deg).to_radians();
	let dlon = (lon2_deg - lon1_deg).to_radians();

	let sin_dlat = (dlat * 0.5).sin();
	let sin_dlon = (dlon * 0.5).sin();
	let a = (sin_dlat * sin_dlat + lat1.cos() * lat2.cos() * sin_dlon * sin_dlon).clamp(0.0, 1.0);
	2.0 * consts::MEAN_RADIUS_IN_METER * a.sqrt().asin()
}
