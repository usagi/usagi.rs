//! Empty-safe environment variable lookup and configuration fallback helpers.
//!
//! Standard [`std::env::var`] returns `Ok("")` when an environment variable is exported as an empty
//! string (common in CI matrices, Dockerfiles, and `.env` templates), which frequently breaks
//! `.ok().or(config_fallback)` chains. These helpers treat unset, non-UTF-8, and whitespace-only
//! values uniformly as `None`.

use std::{ffi::OsStr, string::String};

/// Reads environment variable `key`, trims leading/trailing whitespace, and returns `Some(value)`
/// only if it is valid UTF-8 and non-empty.
#[must_use]
pub fn var_non_empty(key: impl AsRef<OsStr>) -> Option<String> {
	let val = std::env::var(key).ok()?;
	let trimmed = val.trim();
	if trimmed.is_empty() { None } else { Some(String::from(trimmed)) }
}

/// Reads environment variable `key` via [`var_non_empty`], falling back to a trimmed non-empty `fallback`
/// (such as a profile/config file field) when the environment variable is unset or blank.
#[must_use]
pub fn var_or_fallback(key: impl AsRef<OsStr>, fallback: Option<&str>) -> Option<String> {
	var_non_empty(key).or_else(|| {
		let fb = fallback?.trim();
		if fb.is_empty() { None } else { Some(String::from(fb)) }
	})
}

/// Parses a boolean environment variable (`"1"`, `"true"`, `"yes"`, `"on"` → `Some(true)`;
/// `"0"`, `"false"`, `"no"`, `"off"` → `Some(false)`, case-insensitively).
///
/// Returns `None` if unset, blank, or unrecognized.
#[must_use]
pub fn var_bool(key: impl AsRef<OsStr>) -> Option<bool> {
	let val = var_non_empty(key)?;
	parse_bool_flag(&val)
}

/// Parses a common boolean flag token (`1/true/yes/on` vs `0/false/no/off`, case-insensitive).
#[must_use]
pub fn parse_bool_flag(raw: &str) -> Option<bool> {
	let s = raw.trim();
	if s.eq_ignore_ascii_case("1") || s.eq_ignore_ascii_case("true") || s.eq_ignore_ascii_case("yes") || s.eq_ignore_ascii_case("on") {
		Some(true)
	} else if s.eq_ignore_ascii_case("0")
		|| s.eq_ignore_ascii_case("false")
		|| s.eq_ignore_ascii_case("no")
		|| s.eq_ignore_ascii_case("off")
	{
		Some(false)
	} else {
		None
	}
}
