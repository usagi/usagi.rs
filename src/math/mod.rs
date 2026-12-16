//! Pure `#![no_std]` numeric clamping, interpolation, range remapping, angle wrapping,
//! and (with `std`) frame-rate-independent exponential smoothing and the 1€ adaptive jitter filter.

/// Clamps `value` to the inclusive range `[min, max]` for any [`PartialOrd`] type.
///
/// If `value` is unordered relative to `min` or `max` (for example `f64::NAN`), `value` is returned unchanged.
///
/// # Panics
///
/// Panics if `min > max` or if `min` / `max` are unordered.
#[inline]
#[must_use]
pub fn clamp<T: PartialOrd>(value: T, min: T, max: T) -> T {
	assert!(min <= max, "usagi::math::clamp requires ordered bounds min <= max");
	if value < min {
		min
	} else if value > max {
		max
	} else {
		value
	}
}

/// `const`-friendly clamping of `f64` `value` into `[min, max]`.
///
/// Returns `f64::NAN` if `value` is `NaN`.
///
/// # Panics
///
/// Panics if `min > max` or if either bound is `NaN`.
#[inline]
#[must_use]
pub const fn clamp_f64(value: f64, min: f64, max: f64) -> f64 {
	assert!(min <= max, "usagi::math::clamp_f64 requires finite ordered bounds min <= max");
	if value.is_nan() {
		value
	} else if value < min {
		min
	} else if value > max {
		max
	} else {
		value
	}
}

/// `const`-friendly clamping of `t` into `[0.0, 1.0]`.
#[inline]
#[must_use]
pub const fn clamp01(t: f64) -> f64 {
	clamp_f64(t, 0.0, 1.0)
}

/// Linearly interpolates between `a` (`t = 0.0`) and `b` (`t = 1.0`) without clamping `t`.
#[inline]
#[must_use]
pub const fn lerp(a: f64, b: f64, t: f64) -> f64 {
	a + (b - a) * t
}

/// Computes the normalized interpolation parameter `t` such that `lerp(a, b, t) == value`.
///
/// Returns `0.0` when `a == b` to avoid division-by-zero `NaN`s on degenerate intervals.
#[inline]
#[must_use]
pub const fn inverse_lerp(a: f64, b: f64, value: f64) -> f64 {
	let span = b - a;
	if span == 0.0 { 0.0 } else { (value - a) / span }
}

/// Affine range remapping from `[in_min, in_max]` onto `[out_min, out_max]` (unclamped).
#[inline]
#[must_use]
pub const fn remap(value: f64, in_min: f64, in_max: f64, out_min: f64, out_max: f64) -> f64 {
	lerp(out_min, out_max, inverse_lerp(in_min, in_max, value))
}

/// Cubic Hermite `smoothstep` (`3t² - 2t³`) mapping `[edge0, edge1]` smoothly onto `[0.0, 1.0]`
/// with zero first derivatives at both endpoints.
#[inline]
#[must_use]
pub const fn smoothstep(edge0: f64, edge1: f64, x: f64) -> f64 {
	let t = clamp01(inverse_lerp(edge0, edge1, x));
	t * t * (3.0 - 2.0 * t)
}

/// Returns `true` if `a` and `b` are within combined absolute (`abs_tol`) or relative (`rel_tol`) tolerance:
/// `|a - b| <= max(abs_tol, rel_tol * max(|a|, |b|))`.
///
/// Returns `false` if either input is `NaN`, and `true` if both are identical infinities.
#[inline]
#[must_use]
pub const fn approx_eq(a: f64, b: f64, abs_tol: f64, rel_tol: f64) -> bool {
	if a.is_nan() || b.is_nan() {
		return false;
	}
	if a == b {
		return true;
	}
	let diff = (a - b).abs();
	let max_mag = a.abs().max(b.abs());
	let scaled_rel = rel_tol * max_mag;
	let limit = abs_tol.max(scaled_rel);
	diff <= limit
}

/// Wraps an arbitrary angle in degrees into the canonical unsigned interval `[0.0, 360.0)`.
///
/// Returns `f64::NAN` if `degrees` is non-finite.
#[inline]
#[must_use]
pub fn wrap_degrees_unsigned(degrees: f64) -> f64 {
	if !degrees.is_finite() {
		return f64::NAN;
	}
	let rem = degrees % 360.0;
	let wrapped = if rem < 0.0 { rem + 360.0 } else { rem };
	if wrapped >= 360.0 { 0.0 } else { wrapped }
}

/// Wraps an arbitrary angle in degrees into the canonical signed longitude interval `[-180.0, 180.0)`.
///
/// Returns `f64::NAN` if `degrees` is non-finite.
#[inline]
#[must_use]
pub fn wrap_degrees_signed(degrees: f64) -> f64 {
	let u = wrap_degrees_unsigned(degrees + 180.0);
	if u.is_nan() { u } else { u - 180.0 }
}

/// Frame-rate-independent exponential decay smoothing (`target + (current - target) * exp(-decay_rate * dt_sec)`).
///
/// Unlike `lerp(current, target, fixed_alpha)` called per frame, `exp_decay_lerp` produces identical trajectories
/// whether evaluated at 30 Hz, 60 Hz, or variable delta times (`dt_sec`).
///
/// - If `dt_sec <= 0.0`, returns `current`.
/// - If `decay_rate <= 0.0`, returns `current`.
#[cfg(feature = "std")]
#[cfg_attr(docsrs, doc(cfg(feature = "std")))]
#[inline]
#[must_use]
pub fn exp_decay_lerp(current: f64, target: f64, decay_rate: f64, dt_sec: f64) -> f64 {
	if dt_sec <= 0.0 || decay_rate <= 0.0 {
		return current;
	}
	target + (current - target) * (-decay_rate * dt_sec).exp()
}

/// Adaptive low-pass jitter filter (**1€ Filter**, Casiez, Roussel & Vogel, CHI 2012) for real-time
/// motion capture, eye/head tracking, and pointer smoothing.
///
/// Uses a low cutoff frequency (`min_cutoff_hz`) when velocity is near zero to suppress stationary jitter,
/// and raises the cutoff linearly with `beta * |dx/dt|` during fast motion to eliminate lag.
///
/// ```rust
/// # #[cfg(feature = "std")]
/// # {
/// use usagi::math::OneEuroFilter;
///
/// let mut filter = OneEuroFilter::new(1.0, 0.05, 1.0);
/// let y0 = filter.filter(10.0, 1.0 / 60.0);
/// assert_eq!(y0, 10.0); // First sample initializes state without startup lag
/// let y1 = filter.filter(10.2, 1.0 / 60.0);
/// assert!(y1 > 10.0 && y1 < 10.2);
/// # }
/// ```
#[cfg(feature = "std")]
#[cfg_attr(docsrs, doc(cfg(feature = "std")))]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OneEuroFilter {
	min_cutoff_hz: f64,
	beta: f64,
	derivative_cutoff_hz: f64,
	prev_value: Option<f64>,
	prev_derivative: f64,
}

#[cfg(feature = "std")]
impl Default for OneEuroFilter {
	fn default() -> Self {
		Self::new(1.0, 0.0, 1.0)
	}
}

#[cfg(feature = "std")]
impl OneEuroFilter {
	/// Creates a new 1€ Filter.
	///
	/// - `min_cutoff_hz`: minimum cutoff frequency in Hz at rest (e.g. `1.0`; lower = smoother at rest).
	/// - `beta`: speed coefficient scaling cutoff increase during fast movement (e.g. `0.007`..`0.1`; `0.0` = constant cutoff).
	/// - `derivative_cutoff_hz`: cutoff frequency in Hz for smoothing the velocity estimate (typically `1.0`).
	#[must_use]
	pub const fn new(min_cutoff_hz: f64, beta: f64, derivative_cutoff_hz: f64) -> Self {
		let min_c = if min_cutoff_hz > 1e-6 { min_cutoff_hz } else { 1e-6 };
		let b = if beta >= 0.0 { beta } else { 0.0 };
		let dc = if derivative_cutoff_hz > 1e-6 { derivative_cutoff_hz } else { 1.0 };
		Self {
			min_cutoff_hz: min_c,
			beta: b,
			derivative_cutoff_hz: dc,
			prev_value: None,
			prev_derivative: 0.0,
		}
	}

	/// Clears internal filter history so the next sample initializes cleanly without step transient.
	#[inline]
	pub fn reset(&mut self) {
		self.prev_value = None;
		self.prev_derivative = 0.0;
	}

	/// Returns the most recent filtered output value, if at least one sample has been processed.
	#[inline]
	#[must_use]
	pub const fn last_value(&self) -> Option<f64> {
		self.prev_value
	}

	/// Filters a new `value` separated from the previous sample by `dt_sec` seconds.
	///
	/// Non-finite inputs or non-positive `dt_sec` safely return the latest valid state (or `value` on first sample).
	#[must_use]
	pub fn filter(&mut self, value: f64, dt_sec: f64) -> f64 {
		if !value.is_finite() {
			return self.prev_value.unwrap_or(value);
		}
		let Some(prev_x) = self.prev_value else {
			self.prev_value = Some(value);
			self.prev_derivative = 0.0;
			return value;
		};
		if !dt_sec.is_finite() || dt_sec <= 0.0 {
			return prev_x;
		}

		let raw_dx = (value - prev_x) / dt_sec;
		let alpha_d = Self::smoothing_factor(dt_sec, self.derivative_cutoff_hz);
		let ed_x = lerp(self.prev_derivative, raw_dx, alpha_d);
		self.prev_derivative = ed_x;

		let cutoff = self.min_cutoff_hz + self.beta * ed_x.abs();
		let alpha = Self::smoothing_factor(dt_sec, cutoff);
		let filtered = lerp(prev_x, value, alpha);
		self.prev_value = Some(filtered);
		filtered
	}

	#[inline]
	fn smoothing_factor(dt_sec: f64, cutoff_hz: f64) -> f64 {
		let tau = 1.0 / (2.0 * core::f64::consts::PI * cutoff_hz);
		1.0 / (1.0 + tau / dt_sec)
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn clamp_integers_and_nan() {
		for v in -16..=-8_i8 {
			assert_eq!(clamp(v, -8, 8), -8);
		}
		for v in -8..=8_i8 {
			assert_eq!(clamp(v, -8, 8), v);
		}
		for v in 8..=16_i8 {
			assert_eq!(clamp(v, -8, 8), 8);
		}
		assert!(clamp(f64::NAN, 0.0, 1.0).is_nan());
		assert!(clamp_f64(f64::NAN, 0.0, 1.0).is_nan());
	}

	#[test]
	fn interpolation_and_angles() {
		assert!(approx_eq(lerp(10.0, 30.0, 0.25), 15.0, 1e-12, 1e-12));
		assert!(approx_eq(inverse_lerp(10.0, 30.0, 15.0), 0.25, 1e-12, 1e-12));
		assert!(approx_eq(inverse_lerp(5.0, 5.0, 5.0), 0.0, 1e-12, 1e-12));
		assert!(approx_eq(remap(25.0, 0.0, 100.0, -2.0, 2.0), -1.0, 1e-12, 1e-12));
		assert!(approx_eq(smoothstep(0.0, 10.0, 5.0), 0.5, 1e-12, 1e-12));
		assert!(approx_eq(smoothstep(0.0, 10.0, -5.0), 0.0, 1e-12, 1e-12));
		assert!(approx_eq(smoothstep(0.0, 10.0, 15.0), 1.0, 1e-12, 1e-12));

		assert!(approx_eq(wrap_degrees_unsigned(-90.0), 270.0, 1e-12, 1e-12));
		assert!(approx_eq(wrap_degrees_unsigned(360.0), 0.0, 1e-12, 1e-12));
		assert!(approx_eq(wrap_degrees_signed(180.0), -180.0, 1e-12, 1e-12));
		assert!(approx_eq(wrap_degrees_signed(190.0), -170.0, 1e-12, 1e-12));
		assert!(approx_eq(wrap_degrees_signed(-190.0), 170.0, 1e-12, 1e-12));
	}

	#[cfg(feature = "std")]
	#[test]
	fn exp_decay_is_frame_rate_independent_and_one_euro_tracks_fast_jumps() {
		// Two 0.5s steps at decay=3.0 must equal one 1.0s step at decay=3.0!
		let one_step = exp_decay_lerp(0.0, 100.0, 3.0, 1.0);
		let mid = exp_decay_lerp(0.0, 100.0, 3.0, 0.5);
		let two_steps = exp_decay_lerp(mid, 100.0, 3.0, 0.5);
		assert!(approx_eq(one_step, two_steps, 1e-12, 1e-12));

		let mut slow = OneEuroFilter::new(1.0, 0.0, 1.0);
		let mut adaptive = OneEuroFilter::new(1.0, 0.5, 1.0);
		let _ = slow.filter(0.0, 1.0 / 60.0);
		let _ = adaptive.filter(0.0, 1.0 / 60.0);
		let s1 = slow.filter(50.0, 1.0 / 60.0);
		let a1 = adaptive.filter(50.0, 1.0 / 60.0);
		assert!(
			a1 > s1 + 20.0,
			"adaptive 1€ filter ({a1}) should catch up much faster than fixed cutoff ({s1})"
		);
	}
}
