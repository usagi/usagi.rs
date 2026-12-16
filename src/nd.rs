//! Safe (`#![forbid(unsafe_code)]`), const-generic N-dimensional slice/vector dimension shifting
//! (`[T] <-> [[T; N]]`) and contiguous row-major 2D grid views ([`Grid2`], [`Grid2Ref`], [`Grid2Mut`]).

use core::{
	fmt::{self, Display, Formatter},
	ops::{Index, IndexMut},
};

#[cfg(feature = "alloc")]
use alloc::vec::Vec;

/// Error returned when shifting buffer dimensions or constructing a 2D grid view fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DimensionShiftError {
	/// Target fixed array dimension `N` was `0`.
	ZeroDimension,
	/// Source slice length `len` was not evenly divisible by `dim` (`remainder = len % dim`).
	NotDivisible {
		/// Source slice element count.
		len: usize,
		/// Requested group dimension `N`.
		dim: usize,
		/// Leftover element count (`len % dim`).
		remainder: usize,
	},
	/// 2D grid `width * height` overflowed or did not equal buffer `len`.
	GridSizeMismatch {
		/// Requested grid width.
		width: usize,
		/// Requested grid height.
		height: usize,
		/// Actual backing buffer length.
		len: usize,
	},
}

impl Display for DimensionShiftError {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		match *self {
			Self::ZeroDimension => f.write_str("target dimension N must be >= 1"),
			Self::NotDivisible { len, dim, remainder } => {
				write!(f, "length {len} is not divisible by dimension {dim} (remainder {remainder})")
			}
			Self::GridSizeMismatch { width, height, len } => {
				write!(f, "grid dimensions {width}x{height} do not match buffer length {len}")
			}
		}
	}
}

impl core::error::Error for DimensionShiftError {}

/// Zero-copy, `unsafe`-free const-generic dimension shifting on `[T]` (`[T] -> &[[T; N]]`).
pub trait SliceDimensionShift<T> {
	/// Reinterprets `&[T]` as `&[[T; N]]` when `self.len()` is an exact multiple of `N`.
	///
	/// # Errors
	///
	/// Returns [`DimensionShiftError::ZeroDimension`] if `N == 0`, or
	/// [`DimensionShiftError::NotDivisible`] if `self.len() % N != 0`.
	fn try_as_arrays<const N: usize>(&self) -> Result<&[[T; N]], DimensionShiftError>;

	/// Reinterprets `&mut [T]` as `&mut [[T; N]]` when `self.len()` is an exact multiple of `N`.
	///
	/// # Errors
	///
	/// Returns [`DimensionShiftError::ZeroDimension`] if `N == 0`, or
	/// [`DimensionShiftError::NotDivisible`] if `self.len() % N != 0`.
	fn try_as_arrays_mut<const N: usize>(&mut self) -> Result<&mut [[T; N]], DimensionShiftError>;
}

impl<T> SliceDimensionShift<T> for [T] {
	#[inline]
	fn try_as_arrays<const N: usize>(&self) -> Result<&[[T; N]], DimensionShiftError> {
		if N == 0 {
			return Err(DimensionShiftError::ZeroDimension);
		}
		let (chunks, rem) = self.as_chunks::<N>();
		if rem.is_empty() {
			Ok(chunks)
		} else {
			Err(DimensionShiftError::NotDivisible {
				len: self.len(),
				dim: N,
				remainder: rem.len(),
			})
		}
	}

	#[inline]
	fn try_as_arrays_mut<const N: usize>(&mut self) -> Result<&mut [[T; N]], DimensionShiftError> {
		if N == 0 {
			return Err(DimensionShiftError::ZeroDimension);
		}
		let len = self.len();
		let (chunks, rem) = self.as_chunks_mut::<N>();
		if rem.is_empty() {
			Ok(chunks)
		} else {
			let rem_len = rem.len();
			Err(DimensionShiftError::NotDivisible {
				len,
				dim: N,
				remainder: rem_len,
			})
		}
	}
}

/// Safely groups an owned `Vec<T>` into `Vec<[T; N]>`, returning the original `Vec<T>` untouched on error.
///
/// # Errors
///
/// Returns `Err((DimensionShiftError, vec))` if `N == 0` or `vec.len() % N != 0`.
#[cfg(feature = "alloc")]
#[cfg_attr(docsrs, doc(cfg(feature = "alloc")))]
#[allow(clippy::missing_panics_doc)]
pub fn vec_into_arrays<T, const N: usize>(vec: Vec<T>) -> Result<Vec<[T; N]>, (DimensionShiftError, Vec<T>)> {
	if N == 0 {
		return Err((DimensionShiftError::ZeroDimension, vec));
	}
	let rem = vec.len() % N;
	if rem != 0 {
		let err = DimensionShiftError::NotDivisible {
			len: vec.len(),
			dim: N,
			remainder: rem,
		};
		return Err((err, vec));
	}
	let group_count = vec.len() / N;
	let mut iter = vec.into_iter();
	let mut out = Vec::with_capacity(group_count);
	for _ in 0..group_count {
		// Every `iter.next()` is guaranteed `Some` because `vec.len() == group_count * N`.
		let arr = core::array::from_fn(|_| iter.next().expect("exact chunk count verified"));
		out.push(arr);
	}
	Ok(out)
}

/// Safely groups an owned `Vec<T>` into `Vec<[T; N]>`, padding any trailing incomplete group with clones of `pad`.
///
/// # Errors
///
/// Returns [`DimensionShiftError::ZeroDimension`] if `N == 0`.
#[cfg(feature = "alloc")]
#[cfg_attr(docsrs, doc(cfg(feature = "alloc")))]
pub fn vec_into_arrays_padded<T: Clone, const N: usize>(mut vec: Vec<T>, pad: T) -> Result<Vec<[T; N]>, DimensionShiftError> {
	if N == 0 {
		return Err(DimensionShiftError::ZeroDimension);
	}
	let rem = vec.len() % N;
	if rem != 0 {
		vec.resize(vec.len() + (N - rem), pad);
	}
	vec_into_arrays::<T, N>(vec).map_err(|(err, _)| err)
}

/// Flattens an owned `Vec<[T; N]>` into a 1D `Vec<T>` preserving element order.
#[cfg(feature = "alloc")]
#[cfg_attr(docsrs, doc(cfg(feature = "alloc")))]
#[must_use]
pub fn vec_flatten_arrays<T, const N: usize>(vec: Vec<[T; N]>) -> Vec<T> {
	let mut out = Vec::with_capacity(vec.len().saturating_mul(N));
	for arr in vec {
		out.extend(arr);
	}
	out
}

/// Borrowed immutable 2D row-major grid view over a contiguous `&[T]` slice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Grid2Ref<'a, T> {
	data: &'a [T],
	width: usize,
	height: usize,
}

impl<'a, T> Grid2Ref<'a, T> {
	/// Wraps `data` as a `width × height` row-major grid view.
	///
	/// # Errors
	///
	/// Returns [`DimensionShiftError::GridSizeMismatch`] if `width * height != data.len()`.
	pub fn new(data: &'a [T], width: usize, height: usize) -> Result<Self, DimensionShiftError> {
		if width.checked_mul(height) != Some(data.len()) {
			return Err(DimensionShiftError::GridSizeMismatch {
				width,
				height,
				len: data.len(),
			});
		}
		Ok(Self { data, width, height })
	}

	/// Grid width (column count).
	#[inline]
	#[must_use]
	pub const fn width(&self) -> usize {
		self.width
	}

	/// Grid height (row count).
	#[inline]
	#[must_use]
	pub const fn height(&self) -> usize {
		self.height
	}

	/// Underlying contiguous row-major slice (`width * height` elements).
	#[inline]
	#[must_use]
	pub const fn as_slice(&self) -> &'a [T] {
		self.data
	}

	/// Checked read at `(x, y)` (`x < width`, `y < height`).
	#[inline]
	#[must_use]
	pub fn get(&self, x: usize, y: usize) -> Option<&'a T> {
		if x < self.width && y < self.height {
			self.data.get(y * self.width + x)
		} else {
			None
		}
	}

	/// Returns row `y` as `&[T]` if `y < height`.
	#[inline]
	#[must_use]
	pub fn row(&self, y: usize) -> Option<&'a [T]> {
		if y < self.height {
			let start = y * self.width;
			Some(&self.data[start..start + self.width])
		} else {
			None
		}
	}
}

impl<T> Index<(usize, usize)> for Grid2Ref<'_, T> {
	type Output = T;

	#[inline]
	fn index(&self, (x, y): (usize, usize)) -> &Self::Output {
		assert!(x < self.width && y < self.height, "Grid2Ref index ({x}, {y}) out of bounds");
		&self.data[y * self.width + x]
	}
}

/// Borrowed mutable 2D row-major grid view over a contiguous `&mut [T]` slice.
#[derive(Debug, PartialEq, Eq)]
pub struct Grid2Mut<'a, T> {
	data: &'a mut [T],
	width: usize,
	height: usize,
}

impl<'a, T> Grid2Mut<'a, T> {
	/// Wraps `data` as a mutable `width × height` row-major grid view.
	///
	/// # Errors
	///
	/// Returns [`DimensionShiftError::GridSizeMismatch`] if `width * height != data.len()`.
	pub fn new(data: &'a mut [T], width: usize, height: usize) -> Result<Self, DimensionShiftError> {
		if width.checked_mul(height) != Some(data.len()) {
			return Err(DimensionShiftError::GridSizeMismatch {
				width,
				height,
				len: data.len(),
			});
		}
		Ok(Self { data, width, height })
	}

	/// Grid width (column count).
	#[inline]
	#[must_use]
	pub const fn width(&self) -> usize {
		self.width
	}

	/// Grid height (row count).
	#[inline]
	#[must_use]
	pub const fn height(&self) -> usize {
		self.height
	}

	/// Underlying contiguous slice.
	#[inline]
	#[must_use]
	pub fn as_slice(&self) -> &[T] {
		self.data
	}

	/// Underlying mutable contiguous slice.
	#[inline]
	pub fn as_mut_slice(&mut self) -> &mut [T] {
		self.data
	}

	/// Checked read at `(x, y)`.
	#[inline]
	#[must_use]
	pub fn get(&self, x: usize, y: usize) -> Option<&T> {
		if x < self.width && y < self.height {
			self.data.get(y * self.width + x)
		} else {
			None
		}
	}

	/// Checked mutable access at `(x, y)`.
	#[inline]
	pub fn get_mut(&mut self, x: usize, y: usize) -> Option<&mut T> {
		if x < self.width && y < self.height {
			self.data.get_mut(y * self.width + x)
		} else {
			None
		}
	}

	/// Returns mutable row `y` if `y < height`.
	#[inline]
	pub fn row_mut(&mut self, y: usize) -> Option<&mut [T]> {
		if y < self.height {
			let start = y * self.width;
			let end = start + self.width;
			Some(&mut self.data[start..end])
		} else {
			None
		}
	}
}

impl<T> Index<(usize, usize)> for Grid2Mut<'_, T> {
	type Output = T;

	#[inline]
	fn index(&self, (x, y): (usize, usize)) -> &Self::Output {
		assert!(x < self.width && y < self.height, "Grid2Mut index ({x}, {y}) out of bounds");
		&self.data[y * self.width + x]
	}
}

impl<T> IndexMut<(usize, usize)> for Grid2Mut<'_, T> {
	#[inline]
	fn index_mut(&mut self, (x, y): (usize, usize)) -> &mut Self::Output {
		assert!(x < self.width && y < self.height, "Grid2Mut index ({x}, {y}) out of bounds");
		&mut self.data[y * self.width + x]
	}
}

/// Owned contiguous row-major 2D grid (`Vec<T>` with `(x, y)` indexing and row/neighbor access).
#[cfg(feature = "alloc")]
#[cfg_attr(docsrs, doc(cfg(feature = "alloc")))]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Grid2<T> {
	data: Vec<T>,
	width: usize,
	height: usize,
}

#[cfg(feature = "alloc")]
impl<T> Grid2<T> {
	/// Constructs a `width × height` grid from an existing row-major `Vec<T>`.
	///
	/// # Errors
	///
	/// Returns [`DimensionShiftError::GridSizeMismatch`] if `width * height != data.len()`.
	pub fn from_vec(data: Vec<T>, width: usize, height: usize) -> Result<Self, DimensionShiftError> {
		if width.checked_mul(height) != Some(data.len()) {
			return Err(DimensionShiftError::GridSizeMismatch {
				width,
				height,
				len: data.len(),
			});
		}
		Ok(Self { data, width, height })
	}

	/// Constructs a `width × height` grid by evaluating `f(x, y)` in row-major order.
	///
	/// # Panics
	///
	/// Panics if `width * height` overflows `usize`.
	#[must_use]
	pub fn from_fn(width: usize, height: usize, mut f: impl FnMut(usize, usize) -> T) -> Self {
		let total = width.checked_mul(height).expect("Grid2::from_fn dimensions overflowed usize");
		let mut data = Vec::with_capacity(total);
		for y in 0..height {
			for x in 0..width {
				data.push(f(x, y));
			}
		}
		Self { data, width, height }
	}

	/// Constructs a `width × height` grid filled with clones of `value`.
	///
	/// # Panics
	///
	/// Panics if `width * height` overflows `usize`.
	#[must_use]
	pub fn filled(width: usize, height: usize, value: T) -> Self
	where
		T: Clone,
	{
		let total = width.checked_mul(height).expect("Grid2::filled dimensions overflowed usize");
		Self {
			data: alloc::vec![value; total],
			width,
			height,
		}
	}

	/// Grid width (column count).
	#[inline]
	#[must_use]
	pub const fn width(&self) -> usize {
		self.width
	}

	/// Grid height (row count).
	#[inline]
	#[must_use]
	pub const fn height(&self) -> usize {
		self.height
	}

	/// Borrows this grid as a [`Grid2Ref`].
	#[inline]
	#[must_use]
	pub fn as_ref(&self) -> Grid2Ref<'_, T> {
		Grid2Ref {
			data: &self.data,
			width: self.width,
			height: self.height,
		}
	}

	/// Mutably borrows this grid as a [`Grid2Mut`].
	#[inline]
	pub fn as_mut(&mut self) -> Grid2Mut<'_, T> {
		Grid2Mut {
			data: &mut self.data,
			width: self.width,
			height: self.height,
		}
	}

	/// Underlying row-major slice.
	#[inline]
	#[must_use]
	pub fn as_slice(&self) -> &[T] {
		&self.data
	}

	/// Underlying mutable row-major slice.
	#[inline]
	pub fn as_mut_slice(&mut self) -> &mut [T] {
		&mut self.data
	}

	/// Consumes the grid and returns the backing row-major `Vec<T>`.
	#[inline]
	#[must_use]
	pub fn into_vec(self) -> Vec<T> {
		self.data
	}

	/// Checked read at `(x, y)`.
	#[inline]
	#[must_use]
	pub fn get(&self, x: usize, y: usize) -> Option<&T> {
		self.as_ref().get(x, y)
	}

	/// Checked mutable access at `(x, y)`.
	#[inline]
	pub fn get_mut(&mut self, x: usize, y: usize) -> Option<&mut T> {
		if x < self.width && y < self.height {
			self.data.get_mut(y * self.width + x)
		} else {
			None
		}
	}

	/// Returns row `y` as `&[T]` if `y < height`.
	#[inline]
	#[must_use]
	pub fn row(&self, y: usize) -> Option<&[T]> {
		self.as_ref().row(y)
	}

	/// Iterates over all rows `&[T]` from top (`y = 0`) to bottom (`y = height - 1`).
	pub fn rows(&self) -> impl ExactSizeIterator<Item = &[T]> {
		let w = self.width;
		(0..self.height).map(move |y| &self.data[y * w..(y + 1) * w])
	}

	/// Maps every cell `(x, y, &T)` into a new `Grid2<U>` of identical dimensions.
	#[must_use]
	pub fn map<U>(&self, mut f: impl FnMut(usize, usize, &T) -> U) -> Grid2<U> {
		let mut out = Vec::with_capacity(self.data.len());
		for y in 0..self.height {
			for x in 0..self.width {
				out.push(f(x, y, &self.data[y * self.width + x]));
			}
		}
		Grid2 {
			data: out,
			width: self.width,
			height: self.height,
		}
	}

	/// Returns up to 4 in-bounds von Neumann (cardinal) neighbor coordinates `(nx, ny)` around `(x, y)`.
	#[must_use]
	pub fn neighbors4(&self, x: usize, y: usize) -> ([Option<(usize, usize)>; 4], usize) {
		neighbors4_in_bounds(x, y, self.width, self.height)
	}
}

#[cfg(feature = "alloc")]
impl<T> Index<(usize, usize)> for Grid2<T> {
	type Output = T;

	#[inline]
	fn index(&self, (x, y): (usize, usize)) -> &Self::Output {
		assert!(x < self.width && y < self.height, "Grid2 index ({x}, {y}) out of bounds");
		&self.data[y * self.width + x]
	}
}

#[cfg(feature = "alloc")]
impl<T> IndexMut<(usize, usize)> for Grid2<T> {
	#[inline]
	fn index_mut(&mut self, (x, y): (usize, usize)) -> &mut Self::Output {
		assert!(x < self.width && y < self.height, "Grid2 index ({x}, {y}) out of bounds");
		&mut self.data[y * self.width + x]
	}
}

/// Computes up to 4 in-bounds cardinal neighbors `(nx, ny)` of `(x, y)` within a `width × height` grid,
/// returning `(coords_prefix, count)`.
#[must_use]
pub const fn neighbors4_in_bounds(x: usize, y: usize, width: usize, height: usize) -> ([Option<(usize, usize)>; 4], usize) {
	let mut out = [None; 4];
	if x >= width || y >= height {
		return (out, 0);
	}
	let mut n = 0;
	if y > 0 {
		out[n] = Some((x, y - 1));
		n += 1;
	}
	if x + 1 < width {
		out[n] = Some((x + 1, y));
		n += 1;
	}
	if y + 1 < height {
		out[n] = Some((x, y + 1));
		n += 1;
	}
	if x > 0 {
		out[n] = Some((x - 1, y));
		n += 1;
	}
	(out, n)
}
