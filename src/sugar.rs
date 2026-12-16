//! Postfix pipeline ([`Pipe`]) and side-effect inspection/mutation ([`Tap`]) combinators.
//!
//! Designed in the same spirit as [`drop_ok`](https://crates.io/crates/drop_ok),
//! [`drop_some`](https://crates.io/crates/drop_some), and [`to_unit`](https://crates.io/crates/to_unit)
//! so multi-step transformations and builder initializations stay readable left-to-right without
//! temporary `let mut` bindings.
//!
//! ## Example
//!
//! ```rust
//! use usagi::sugar::{Pipe, Tap};
//!
//! let result = "  42 "
//!     .pipe(str::trim)
//!     .pipe(|s| s.parse::<i32>())
//!     .unwrap()
//!     .pipe(|n| n * 2);
//! assert_eq!(result, 84);
//!
//! let items = [3, 1, 2].tap_mut(|arr| arr.sort_unstable());
//! assert_eq!(items, [1, 2, 3]);
//! ```

/// Universal postfix value-transformation combinator (`.pipe(f)`).
///
/// Blanket-implemented for every type `T` (including `?Sized` for [`pipe_ref`](Pipe::pipe_ref)
/// and [`pipe_mut`](Pipe::pipe_mut)).
pub trait Pipe {
	/// Passes `self` by value into `f` and returns `f(self)`.
	#[inline]
	fn pipe<R>(self, f: impl FnOnce(Self) -> R) -> R
	where
		Self: Sized,
	{
		f(self)
	}

	/// Passes `&self` into `f` and returns `f(&self)`.
	#[inline]
	fn pipe_ref<'a, R>(&'a self, f: impl FnOnce(&'a Self) -> R) -> R {
		f(self)
	}

	/// Passes `&mut self` into `f` and returns `f(&mut self)`.
	#[inline]
	fn pipe_mut<'a, R>(&'a mut self, f: impl FnOnce(&'a mut Self) -> R) -> R {
		f(self)
	}
}

impl<T: ?Sized> Pipe for T {}

/// Universal postfix inspection and in-place mutation combinator (`.tap(f)` / `.tap_mut(f)`).
///
/// Blanket-implemented for every sized type `T`.
pub trait Tap: Sized {
	/// Calls `f(&self)` for side effects (logging, assertions, metrics) and returns `self` unchanged.
	#[inline]
	#[must_use]
	fn tap(self, f: impl FnOnce(&Self)) -> Self {
		f(&self);
		self
	}

	/// Calls `f(&mut self)` to mutate `self` in place and returns the modified `self`.
	#[inline]
	#[must_use]
	fn tap_mut(mut self, f: impl FnOnce(&mut Self)) -> Self {
		f(&mut self);
		self
	}
}

impl<T> Tap for T {}
