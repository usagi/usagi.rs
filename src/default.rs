//! Zero-dependency default-value constructors and predicates compatible with
//! `#[serde(default = "...", skip_serializing_if = "...")]`.
//!
//! Eliminates repetitive private `fn bool_true() -> bool { true }` helpers across configuration crates
//! without requiring `usagi` itself to depend on `serde`.

/// Returns `true` (for `#[serde(default = "usagi::default::bool_true")]`).
#[inline]
#[must_use]
pub const fn bool_true() -> bool {
	true
}

/// Returns `false` (for `#[serde(default = "usagi::default::bool_false")]`).
#[inline]
#[must_use]
pub const fn bool_false() -> bool {
	false
}

/// Returns `true` if `*value == false` (for `#[serde(skip_serializing_if = "usagi::default::is_false")]`).
#[inline]
#[must_use]
pub const fn is_false(value: &bool) -> bool {
	!*value
}

/// Returns `true` if `*value == true` (for `#[serde(skip_serializing_if = "usagi::default::is_true")]`).
#[inline]
#[must_use]
pub const fn is_true(value: &bool) -> bool {
	*value
}

/// Returns `true` if `*value == T::default()` (for `#[serde(skip_serializing_if = "usagi::default::is_default")]`).
#[inline]
#[must_use]
pub fn is_default<T: Default + PartialEq>(value: &T) -> bool {
	*value == T::default()
}
