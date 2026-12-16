//! Confined relative path validation guarding archive extraction, asset bundles, and project workspaces
//! against directory traversal (`..`) and root/drive-prefix escapes.

use std::{
	fmt::{self, Display, Formatter},
	path::{Component, Path, PathBuf},
};

/// Error returned when a candidate relative path escapes its confinement root or is empty.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SafePathError {
	/// Path was empty or consisted solely of `.` current-directory components.
	Empty,
	/// Path contained a root `/` or Windows drive/UNC prefix (`C:\`, `\\server\share`).
	AbsoluteOrPrefixed,
	/// Path contained a parent-directory traversal component (`..`).
	ParentTraversal,
}

impl Display for SafePathError {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		match *self {
			Self::Empty => f.write_str("relative path must contain at least one normal component"),
			Self::AbsoluteOrPrefixed => f.write_str("path must be relative and must not contain a root or drive/UNC prefix"),
			Self::ParentTraversal => f.write_str("path must not contain `..` parent traversal components"),
		}
	}
}

impl std::error::Error for SafePathError {}

/// Validates that `path` is a non-empty, purely lexical relative path containing only normal components
/// (no leading `/`, no Windows drive/UNC prefix, and no `..` parent traversal).
///
/// Also rejects embedded raw `'\\'` separators inside components on non-Windows targets so archive
/// manifests crafted on Windows cannot smuggle backslash traversal on POSIX systems.
///
/// # Errors
///
/// Returns [`SafePathError`] if `path` is empty, rooted/prefixed, or contains `..`.
pub fn validate_safe_relative_path(path: &Path) -> Result<&Path, SafePathError> {
	let mut has_normal = false;
	for comp in path.components() {
		match comp {
			Component::Normal(seg) => {
				if let Some(s) = seg.to_str() {
					if s == ".." || s.contains('\\') {
						return Err(SafePathError::ParentTraversal);
					}
					if s.contains(':') {
						return Err(SafePathError::AbsoluteOrPrefixed);
					}
				}
				has_normal = true;
			}
			Component::CurDir => {}
			Component::ParentDir => return Err(SafePathError::ParentTraversal),
			Component::RootDir | Component::Prefix(_) => return Err(SafePathError::AbsoluteOrPrefixed),
		}
	}
	if has_normal { Ok(path) } else { Err(SafePathError::Empty) }
}

/// Returns `true` if [`validate_safe_relative_path(path)`](validate_safe_relative_path) succeeds.
#[inline]
#[must_use]
pub fn is_safe_relative_path(path: impl AsRef<Path>) -> bool {
	validate_safe_relative_path(path.as_ref()).is_ok()
}

/// Validates `relative` via [`validate_safe_relative_path`] and joins normalized normal components onto `base_dir`.
///
/// # Errors
///
/// Returns [`SafePathError`] if `relative` is empty, rooted/prefixed, or attempts `..` traversal.
pub fn resolve_confined_path(base_dir: &Path, relative: impl AsRef<Path>) -> Result<PathBuf, SafePathError> {
	let rel = validate_safe_relative_path(relative.as_ref())?;
	let mut out = base_dir.to_path_buf();
	for comp in rel.components() {
		if let Component::Normal(seg) = comp {
			out.push(seg);
		}
	}
	Ok(out)
}
