#[cfg(feature = "alloc")]
extern crate alloc;

use usagi::{
	coords::{CoordFrame3, SignedAxis3},
	default::{bool_false, bool_true, is_default, is_false, is_true},
	nd::{DimensionShiftError, Grid2Mut, Grid2Ref},
	prelude::*,
	text::{non_empty_trimmed, split_n_optional, split_n_trimmed},
	web_mercator, wgs84,
};

#[test]
fn sugar_pipe_and_tap_chains() {
	let computed = "  21  "
		.trimmed_non_empty()
		.expect("non-empty")
		.pipe(|s| s.parse::<i32>().expect("int"))
		.pipe(|n| n * 2);
	assert_eq!(computed, 42);

	let mut side_effect = 0;
	let sorted = [9, 3, 5, 1].tap(|arr| side_effect = arr.len()).tap_mut(|arr| arr.sort_unstable());
	assert_eq!(side_effect, 4);
	assert_eq!(sorted, [1, 3, 5, 9]);

	assert!(bool_true());
	assert!(!bool_false());
	assert!(is_true(&true));
	assert!(is_false(&false));
	assert!(is_default(&0_i32));
	assert!(!is_default(&7_i32));
}

#[test]
fn text_splitting_and_hygiene() {
	assert_eq!(non_empty_trimmed("   \t\n "), None);
	assert_eq!("".none_if_empty(), None);
	assert_eq!("ok".none_if_empty(), Some("ok"));

	assert_eq!(split_n_optional::<0>("a:b", ":"), []);
	assert_eq!(split_n_optional::<1>("a:b", ":"), [Some("a:b")]);
	assert_eq!(
		split_n_optional::<4>("a:b:c:d:e", ":"),
		[Some("a"), Some("b"), Some("c"), Some("d:e")]
	);
	assert_eq!(split_n_trimmed::<3>(" alpha , beta ", ","), [Some("alpha"), Some("beta"), None]);
	assert_eq!(split_n_trimmed::<2>("  untouched  ", ","), [Some("  untouched  "), None]);

	#[cfg(feature = "alloc")]
	{
		use usagi::text::{normalize_interstitial_cjk_spaces, sanitize_filename};

		assert_eq!(
			normalize_interstitial_cjk_spaces("実 は　今 誤 認識 に つい て"),
			"実は今誤認識について"
		);
		assert_eq!(
			normalize_interstitial_cjk_spaces("OpenAI と Gemini 4 で 試 験 す る"),
			"OpenAI と Gemini 4 で試験する"
		);
		assert_eq!(sanitize_filename("  羊蹄山:CS2/Map*.png. ", '_'), "羊蹄山_CS2_Map_.png");
		assert_eq!(sanitize_filename("con.json", '_'), "_con.json");
		assert_eq!(sanitize_filename("LPT9", '_'), "_LPT9");
		assert_eq!(sanitize_filename("...", '_'), "_");
	}
}

#[test]
fn nd_dimension_shifting_and_grid2() {
	let mut raw = [1, 2, 3, 4, 5, 6];
	assert_eq!(raw.try_as_arrays::<2>(), Ok(&[[1, 2], [3, 4], [5, 6]][..]));
	assert_eq!(
		raw.try_as_arrays::<4>(),
		Err(DimensionShiftError::NotDivisible {
			len: 6,
			dim: 4,
			remainder: 2
		})
	);
	assert_eq!(raw.try_as_arrays::<0>(), Err(DimensionShiftError::ZeroDimension));

	{
		let pairs = raw.try_as_arrays_mut::<3>().expect("3D");
		pairs[1][0] = 40;
	}
	assert_eq!(raw, [1, 2, 3, 40, 5, 6]);

	let gref = Grid2Ref::new(&raw, 3, 2).expect("3x2 grid");
	assert_eq!(gref[(0, 1)], 40);
	assert_eq!(gref.row(1), Some(&[40, 5, 6][..]));
	assert_eq!(gref.get(3, 0), None);

	{
		let mut gmut = Grid2Mut::new(&mut raw, 3, 2).expect("3x2 mut");
		gmut[(2, 1)] = 60;
	}
	assert_eq!(raw[5], 60);

	#[cfg(feature = "alloc")]
	{
		use usagi::nd::{vec_flatten_arrays, vec_into_arrays, vec_into_arrays_padded};

		let vec = alloc::vec![10, 20, 30, 40, 50, 60];
		let shifted = vec_into_arrays::<_, 3>(vec).expect("into 3D");
		assert_eq!(shifted, alloc::vec![[10, 20, 30], [40, 50, 60]]);
		let flat = vec_flatten_arrays(shifted);
		assert_eq!(flat, alloc::vec![10, 20, 30, 40, 50, 60]);

		let padded = vec_into_arrays_padded::<_, 4>(alloc::vec![1, 2, 3, 4, 5], 0).expect("padded 4D");
		assert_eq!(padded, alloc::vec![[1, 2, 3, 4], [5, 0, 0, 0]]);

		let grid = Grid2::from_fn(4, 3, |x, y| y * 10 + x);
		assert_eq!(grid[(2, 1)], 12);
		let (_, n_corner) = grid.neighbors4(0, 0);
		let (_, n_center) = grid.neighbors4(1, 1);
		assert_eq!(n_corner, 2);
		assert_eq!(n_center, 4);
		let doubled = grid.map(|_, _, &v| v * 2);
		assert_eq!(doubled[(2, 1)], 24);
	}
}

#[test]
fn coords_3d_frames_and_handedness() {
	const {
		assert!(CoordFrame3::OPENGL_Y_UP_RH.is_orthogonal());
		assert!(CoordFrame3::OPENGL_Y_UP_RH.is_right_handed());
		assert!(CoordFrame3::GLTF_Y_UP_RH.is_right_handed());
		assert!(CoordFrame3::BLENDER_Z_UP_RH.is_right_handed());
		assert!(CoordFrame3::GIS_NED.is_right_handed());
		assert!(!CoordFrame3::UNITY_Y_UP_LH.is_right_handed());
		assert!(!CoordFrame3::UNREAL_Z_UP_LH.is_right_handed());
		assert!(CoordFrame3::try_new(SignedAxis3::PosX, SignedAxis3::NegX, SignedAxis3::PosY).is_none());
	}

	let frames = [
		CoordFrame3::OPENGL_Y_UP_RH,
		CoordFrame3::GLTF_Y_UP_RH,
		CoordFrame3::UNITY_Y_UP_LH,
		CoordFrame3::BLENDER_Z_UP_RH,
		CoordFrame3::GIS_NED,
		CoordFrame3::UNREAL_Z_UP_LH,
	];
	let p_enu = [12.5, -34.0, 7.25];
	for &a in &frames {
		for &b in &frames {
			let in_a = CoordFrame3::GIS_ENU.convert_to(a, p_enu);
			let in_b = a.convert_to(b, in_a);
			let back = b.convert_to(CoordFrame3::GIS_ENU, in_b);
			assert_eq!(back, p_enu, "lossless round-trip failed for {a:?} -> {b:?}");
		}
	}
}

#[test]
fn wgs84_and_web_mercator_no_std() {
	assert!((wgs84::consts::MAJOR_RADIUS_IN_METER - 6_378_137.0).abs() < 1e-9);
	assert!((wgs84::consts::MINOR_RADIUS_IN_METER - 6_356_752.314_245_179).abs() < 1e-6);
	const {
		assert!(wgs84::consts::MAJOR_RADIUS_IN_METER > wgs84::consts::MINOR_RADIUS_IN_METER);
	}
	assert_eq!(web_mercator::tiles_in_arris(0), 1);
	assert_eq!(web_mercator::pixels_in_arris(24), 256_u64 << 24);
	assert_eq!(web_mercator::pixel_to_tile(512 + 42, 768 + 99), (2, 3));
	for (utx, uty) in web_mercator::to_upper_tiles(14_600, 6_031) {
		assert_eq!(web_mercator::to_lower_tile(utx, uty), (14_600, 6_031));
	}
}

#[cfg(feature = "std")]
#[test]
fn std_geodesy_env_fs_and_cancel_latch() {
	use std::path::Path;
	use usagi::{
		env::{parse_bool_flag, var_or_fallback},
		fs::{SafePathError, is_safe_relative_path, resolve_confined_path, validate_safe_relative_path},
	};

	// Sapporo Clock Tower <-> Mt. Yotei (~49.8 km)
	let dist_m = wgs84::haversine_distance_m(141.354_389, 43.062_083, 140.811_400, 42.826_700);
	assert!((dist_m - 51_400.0).abs() < 2_500.0, "unexpected distance: {dist_m}");

	let (lon0, lat0) = (141.354_389_f64, 43.062_083_f64);
	for lod in 0..=28_u8 {
		let (fx, fy) = web_mercator::angle_to_pixel_f64(lon0, lat0, lod);
		let (flon, flat) = web_mercator::pixel_to_angle_f64(fx, fy, lod);
		assert!(approx_eq(flon, lon0, 1e-10, 1e-10));
		assert!(approx_eq(flat, lat0, 1e-10, 1e-10));
	}

	// Env helpers
	assert_eq!(
		var_or_fallback("USAGI_DEFINITELY_UNSET_TEST_VAR_2026", Some("  fallback_val ")),
		Some(String::from("fallback_val"))
	);
	assert_eq!(var_or_fallback("USAGI_DEFINITELY_UNSET_TEST_VAR_2026", Some("   ")), None);
	assert_eq!(parse_bool_flag("TRUE"), Some(true));
	assert_eq!(parse_bool_flag("off"), Some(false));
	assert_eq!(parse_bool_flag("maybe"), None);

	// Safe relative path confinement
	assert!(is_safe_relative_path("assets/textures/albedo.png"));
	assert_eq!(
		validate_safe_relative_path(Path::new("../secret.toml")),
		Err(SafePathError::ParentTraversal)
	);
	assert_eq!(
		validate_safe_relative_path(Path::new("/etc/passwd")),
		Err(SafePathError::AbsoluteOrPrefixed)
	);
	assert_eq!(validate_safe_relative_path(Path::new("")), Err(SafePathError::Empty));
	let joined = resolve_confined_path(Path::new("workspace"), "models/./avatar.vrm").expect("confined");
	assert!(joined.ends_with(Path::new("models").join("avatar.vrm")));

	// Idempotent CancelLatch
	let latch = CancelLatch::new();
	assert_eq!(latch.check(), Ok(()));
	assert!(latch.trigger("ctrl_c"));
	assert!(!latch.trigger("second_reason"));
	assert_eq!(latch.reason(), Some("ctrl_c"));
	assert_eq!(latch.check(), Err("ctrl_c"));
}

#[test]
fn prelude_optional_facade() {
	assert_eq!(clamp(99, 0, 10), 10);
	assert!(approx_eq(lerp(0.0, 10.0, 0.5), 5.0, 1e-12, 1e-12));

	#[cfg(feature = "drop-ok")]
	{
		let r: Result<i32, &str> = Ok(42);
		assert_eq!(r.drop_ok(), Ok(()));
	}
	#[cfg(feature = "drop-some")]
	{
		assert_eq!(Some(42).drop_some(), Some(()));
	}
	#[cfg(feature = "to-unit")]
	{
		123.into_unit();
	}
	#[cfg(feature = "strip-bom")]
	{
		assert_eq!("\u{feff}usagi".strip_bom(), "usagi");
	}
	#[cfg(feature = "si-unit-prefix")]
	{
		assert_eq!(SiUnitPrefix::k.as_exp(), 3);
	}
	#[cfg(feature = "arithmetic-sign")]
	{
		assert_eq!(Sign::Negative * 5_i32, -5);
	}
}
