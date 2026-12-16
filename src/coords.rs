//! Pure `#![no_std]`, `const fn` 3D orthogonal coordinate-frame definitions and lossless axis conversions.
//!
//! Bridges left-handed and right-handed coordinate systems across CAD, GIS, 3D engines, and avatar formats:
//! - [`CoordFrame3::OPENGL_Y_UP_RH`] (`+X` right, `+Y` up, `-Z` forward — WebGL / OpenGL / Three.js)
//! - [`CoordFrame3::GLTF_Y_UP_RH`] (`-X` right / `+X` character-left, `+Y` up, `+Z` character-forward — glTF 2.0 / VRM)
//! - [`CoordFrame3::UNITY_Y_UP_LH`] (`+X` right, `+Y` up, `+Z` forward — Unity / VMC / DirectX)
//! - [`CoordFrame3::BLENDER_Z_UP_RH`] / [`CoordFrame3::GIS_ENU`] (`+X` East/right, `+Y` North/forward, `+Z` Up — Blender / CAD / ENU GIS)
//! - [`CoordFrame3::UNREAL_Z_UP_LH`] (`+X` forward, `+Y` right, `+Z` up — Unreal Engine)
//! - [`CoordFrame3::GIS_NED`] (`+X` North/forward, `+Y` East/right, `+Z` Down — aerospace / marine NED)
//!
//! ## Example
//!
//! ```rust
//! use usagi::coords::CoordFrame3;
//!
//! // Point 10 m East (right), 20 m North (forward), 5 m Up in GIS ENU (`[10, 20, 5]`)
//! let enu = [10.0, 20.0, 5.0];
//!
//! // Convert into Unity (`+X` right = 10, `+Y` up = 5, `+Z` forward = 20):
//! let unity = CoordFrame3::GIS_ENU.convert_to(CoordFrame3::UNITY_Y_UP_LH, enu);
//! assert_eq!(unity, [10.0, 5.0, 20.0]);
//!
//! // Convert into OpenGL / WebGL (`+X` right = 10, `+Y` up = 5, `-Z` forward => Z = -20):
//! let gl = CoordFrame3::GIS_ENU.convert_to(CoordFrame3::OPENGL_Y_UP_RH, enu);
//! assert_eq!(gl, [10.0, 5.0, -20.0]);
//! ```

/// Unsigned 3D Cartesian coordinate axis (`X = 0`, `Y = 1`, `Z = 2`).
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Axis3 {
	/// First coordinate component (`index = 0`).
	X = 0,
	/// Second coordinate component (`index = 1`).
	Y = 1,
	/// Third coordinate component (`index = 2`).
	Z = 2,
}

impl Axis3 {
	/// Array index (`0`, `1`, or `2`).
	#[inline]
	#[must_use]
	pub const fn index(self) -> usize {
		self as usize
	}
}

/// Signed 3D Cartesian coordinate axis (`±X`, `±Y`, `±Z`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SignedAxis3 {
	/// `+X` (`[+1, 0, 0]`).
	PosX,
	/// `-X` (`[-1, 0, 0]`).
	NegX,
	/// `+Y` (`[0, +1, 0]`).
	PosY,
	/// `-Y` (`[0, -1, 0]`).
	NegY,
	/// `+Z` (`[0, 0, +1]`).
	PosZ,
	/// `-Z` (`[0, 0, -1]`).
	NegZ,
}

impl SignedAxis3 {
	/// Unsigned underlying [`Axis3`].
	#[inline]
	#[must_use]
	pub const fn axis(self) -> Axis3 {
		match self {
			Self::PosX | Self::NegX => Axis3::X,
			Self::PosY | Self::NegY => Axis3::Y,
			Self::PosZ | Self::NegZ => Axis3::Z,
		}
	}

	/// Direction sign (`+1` or `-1`).
	#[inline]
	#[must_use]
	pub const fn sign_i8(self) -> i8 {
		match self {
			Self::PosX | Self::PosY | Self::PosZ => 1,
			Self::NegX | Self::NegY | Self::NegZ => -1,
		}
	}

	/// Returns the opposite signed axis (`+X <-> -X`, etc.).
	#[inline]
	#[must_use]
	pub const fn neg(self) -> Self {
		match self {
			Self::PosX => Self::NegX,
			Self::NegX => Self::PosX,
			Self::PosY => Self::NegY,
			Self::NegY => Self::PosY,
			Self::PosZ => Self::NegZ,
			Self::NegZ => Self::PosZ,
		}
	}

	/// Unit basis vector in `f64` (`[±1.0, 0.0, 0.0]`, etc.).
	#[inline]
	#[must_use]
	pub const fn unit_vec(self) -> [f64; 3] {
		match self {
			Self::PosX => [1.0, 0.0, 0.0],
			Self::NegX => [-1.0, 0.0, 0.0],
			Self::PosY => [0.0, 1.0, 0.0],
			Self::NegY => [0.0, -1.0, 0.0],
			Self::PosZ => [0.0, 0.0, 1.0],
			Self::NegZ => [0.0, 0.0, -1.0],
		}
	}

	/// Extracts this signed axis component from `point` (`+point[i]` or `-point[i]`).
	#[inline]
	#[must_use]
	pub const fn extract(self, point: [f64; 3]) -> f64 {
		let v = point[self.axis().index()];
		if self.sign_i8() < 0 { -v } else { v }
	}

	/// Extracts this signed axis component from an `f32` `point`.
	#[inline]
	#[must_use]
	pub const fn extract_f32(self, point: [f32; 3]) -> f32 {
		let v = point[self.axis().index()];
		if self.sign_i8() < 0 { -v } else { v }
	}
}

/// Orthogonal 3D coordinate frame defined by which signed axis represents semantic
/// **Right (East)**, **Up (Zenith)**, and **Forward (North)**.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CoordFrame3 {
	/// Signed axis pointing Right / East.
	pub right: SignedAxis3,
	/// Signed axis pointing Up / Zenith.
	pub up: SignedAxis3,
	/// Signed axis pointing Forward / North.
	pub forward: SignedAxis3,
}

impl CoordFrame3 {
	/// OpenGL / WebGL / Three.js camera-aligned right-handed Y-up (`+X` right, `+Y` up, `-Z` forward).
	pub const OPENGL_Y_UP_RH: Self = Self {
		right: SignedAxis3::PosX,
		up: SignedAxis3::PosY,
		forward: SignedAxis3::NegZ,
	};

	/// glTF 2.0 / VRM 1.0 character-forward right-handed Y-up (`-X` character-right, `+Y` up, `+Z` character-forward).
	pub const GLTF_Y_UP_RH: Self = Self {
		right: SignedAxis3::NegX,
		up: SignedAxis3::PosY,
		forward: SignedAxis3::PosZ,
	};

	/// Unity / DirectX / VMC left-handed Y-up (`+X` right, `+Y` up, `+Z` forward).
	pub const UNITY_Y_UP_LH: Self = Self {
		right: SignedAxis3::PosX,
		up: SignedAxis3::PosY,
		forward: SignedAxis3::PosZ,
	};

	/// Blender / CAD / GIS East-North-Up right-handed Z-up (`+X` East/right, `+Y` North/forward, `+Z` Up).
	pub const BLENDER_Z_UP_RH: Self = Self {
		right: SignedAxis3::PosX,
		up: SignedAxis3::PosZ,
		forward: SignedAxis3::PosY,
	};

	/// Geodetic local tangent plane East-North-Up (`+X` East, `+Y` North, `+Z` Up; alias of [`BLENDER_Z_UP_RH`](Self::BLENDER_Z_UP_RH)).
	pub const GIS_ENU: Self = Self::BLENDER_Z_UP_RH;

	/// Aerospace / marine North-East-Down right-handed frame (`+X` North/forward, `+Y` East/right, `+Z` Down / `-Z` Up).
	pub const GIS_NED: Self = Self {
		right: SignedAxis3::PosY,
		up: SignedAxis3::NegZ,
		forward: SignedAxis3::PosX,
	};

	/// Unreal Engine left-handed Z-up (`+X` forward, `+Y` right, `+Z` up).
	pub const UNREAL_Z_UP_LH: Self = Self {
		right: SignedAxis3::PosY,
		up: SignedAxis3::PosZ,
		forward: SignedAxis3::PosX,
	};

	/// Constructs a new orthogonal frame, returning `None` if two semantic directions share the same unsigned axis.
	#[inline]
	#[must_use]
	pub const fn try_new(right: SignedAxis3, up: SignedAxis3, forward: SignedAxis3) -> Option<Self> {
		let cand = Self { right, up, forward };
		if cand.is_orthogonal() { Some(cand) } else { None }
	}

	/// Returns `true` if `right`, `up`, and `forward` occupy all three distinct Cartesian axes `(X, Y, Z)`.
	#[inline]
	#[must_use]
	pub const fn is_orthogonal(self) -> bool {
		let rx = self.right.axis().index();
		let ux = self.up.axis().index();
		let fx = self.forward.axis().index();
		rx != ux && ux != fx && rx != fx
	}

	/// Returns `true` if the frame is right-handed (`right × forward == up`), or `false` if left-handed (`right × forward == -up`).
	#[must_use]
	pub const fn is_right_handed(self) -> bool {
		let r = self.right.unit_vec();
		let f = self.forward.unit_vec();
		let u = self.up.unit_vec();
		let cx = r[1] * f[2] - r[2] * f[1];
		let cy = r[2] * f[0] - r[0] * f[2];
		let cz = r[0] * f[1] - r[1] * f[0];
		(cx * u[0] + cy * u[1] + cz * u[2]) > 0.0
	}

	/// Losslessly converts an `f64` 3D point/vector from `self` into `target` (pure permutation + sign flip).
	#[inline]
	#[must_use]
	pub const fn convert_to(self, target: Self, point: [f64; 3]) -> [f64; 3] {
		let r = self.right.extract(point);
		let u = self.up.extract(point);
		let f = self.forward.extract(point);

		let mut out = [0.0_f64; 3];
		out[target.right.axis().index()] = if target.right.sign_i8() < 0 { -r } else { r };
		out[target.up.axis().index()] = if target.up.sign_i8() < 0 { -u } else { u };
		out[target.forward.axis().index()] = if target.forward.sign_i8() < 0 { -f } else { f };
		out
	}

	/// Losslessly converts an `f32` 3D point/vector from `self` into `target` (pure permutation + sign flip).
	#[inline]
	#[must_use]
	pub const fn convert_to_f32(self, target: Self, point: [f32; 3]) -> [f32; 3] {
		let r = self.right.extract_f32(point);
		let u = self.up.extract_f32(point);
		let f = self.forward.extract_f32(point);

		let mut out = [0.0_f32; 3];
		out[target.right.axis().index()] = if target.right.sign_i8() < 0 { -r } else { r };
		out[target.up.axis().index()] = if target.up.sign_i8() < 0 { -u } else { u };
		out[target.forward.axis().index()] = if target.forward.sign_i8() < 0 { -f } else { f };
		out
	}
}
