[![github]](https://github.com/usagi/usagi.rs)&ensp;[![crates-io]](https://crates.io/crates/usagi)&ensp;[![docs-rs]](https://docs.rs/usagi)&ensp;[![ci]](https://github.com/usagi/usagi.rs/actions/workflows/ci.yml)

[github]: https://img.shields.io/badge/github-8da0cb?style=for-the-badge&labelColor=555555&logo=github
[crates-io]: https://img.shields.io/badge/crates.io-fc8d62?style=for-the-badge&labelColor=555555&logo=rust
[docs-rs]: https://img.shields.io/badge/docs.rs-66c2a5?style=for-the-badge&labelColor=555555&logo=docs.rs
[ci]: https://img.shields.io/github/actions/workflow/status/usagi/usagi.rs/ci.yml?style=for-the-badge&labelColor=555555&logo=githubactions&label=CI

# usagi (`usagi.rs`)

Common `#![no_std]` / `std` algorithms, ergonomic idioms, and an optional unified prelude facade distilled across **USAGI.NETWORK** open-source Rust projects.

- **Zero external dependencies by default** (`default = ["std"]`, pure `#![no_std]` core when `default-features = false`, `#![forbid(unsafe_code)]`).
- **Modular, practical building blocks**:
  - **`usagi::sugar`**: Postfix `.pipe(f)`, `.tap(f)`, and `.tap_mut(f)` combinators for clean left-to-right expression chains.
  - **`usagi::text`**: `.trimmed_non_empty()`, const-generic `[Option<&str>; N]` splitting (`split_n_optional`, `split_n_trimmed`), STT/OCR Japanese interstitial space normalizer (`normalize_interstitial_cjk_spaces`), and Windows/POSIX-safe `sanitize_filename`.
  - **`usagi::nd`**: Safe const-generic slice/vector dimension shifting (`try_as_arrays::<N>`, `vec_into_arrays::<T, N>`, `vec_flatten_arrays`) and contiguous row-major 2D grids (`Grid2<T>`, `Grid2Ref`, `Grid2Mut`).
  - **`usagi::coords`**: Lossless `const fn` 3D orthogonal coordinate-frame conversions (`OPENGL_Y_UP_RH`, `GLTF_Y_UP_RH`, `UNITY_Y_UP_LH`, `BLENDER_Z_UP_RH`, `GIS_ENU`, `GIS_NED`, `UNREAL_Z_UP_LH`).
  - **`usagi::math`**: `clamp`, `clamp_f64`, `clamp01`, `lerp`, `inverse_lerp`, `remap`, `smoothstep`, `approx_eq`, degree wrapping, frame-rate-independent `exp_decay_lerp`, and real-time **1€ Filter** (`OneEuroFilter`).
  - **`usagi::wgs84` & `usagi::web_mercator`**: Exact NGA WGS 84 ellipsoid constants, Haversine distance, and overflow-safe `u64` / sub-pixel `f64` slippy-map tile projections.
  - **`usagi::default` / `env` / `fs` / `sync`**: Serde-ready default predicates (`bool_true`, `is_default`), blank-safe env lookups (`var_non_empty`, `var_or_fallback`), path-traversal-guarded `validate_safe_relative_path` / `resolve_confined_path`, and runtime-agnostic idempotent `CancelLatch<R>`.
  - **Optional `usagi::prelude` ecosystem facade**: Pull in any subset of USAGI.NETWORK micro-crates (`sugars`, `full`, or individual crate features) under one dependency.

## Quick Start

```toml
[dependencies]
# Zero-dependency core (`std`):
usagi = "1.0"

# Pure `#![no_std]` core (or `features = ["alloc"]`):
# usagi = { version = "1.0", default-features = false }

# Include the zero-dep `#![no_std]` syntax-sugar bundle (`drop_ok`, `drop_some`, `to_unit`, `strip_bom`):
# usagi = { version = "1.0", features = ["sugars"] }

# Or enable the full USAGI.NETWORK utility suite:
# usagi = { version = "1.0", features = ["full"] }
```

```rust
use usagi::{
	coords::CoordFrame3,
	prelude::*,
	text::{normalize_interstitial_cjk_spaces, sanitize_filename, split_n_trimmed},
	web_mercator,
};

// 1. Postfix pipeline & text hygiene
let clean = normalize_interstitial_cjk_spaces("実 は Rust と WebGL で 地 形 を 描 画")
	.pipe(|s| sanitize_filename(&s, '_'));
assert_eq!(clean, "実は Rust と WebGL で地形を描画");

let [host, port, path] = split_n_trimmed::<3>(" 127.0.0.1 : 8080 ", ":");
assert_eq!((host, port, path), (Some("127.0.0.1"), Some("8080"), None));

// 2. Safe const-generic dimension shifting & 3D coordinate frames
let vertices = [10.0, 20.0, 5.0, -5.0, 15.0, 2.0];
let points_3d = vertices.try_as_arrays::<3>().unwrap();
assert_eq!(
	CoordFrame3::GIS_ENU.convert_to(CoordFrame3::UNITY_Y_UP_LH, points_3d[0]),
	[10.0, 5.0, 20.0]
);

// 3. Geodesy & slippy-map tiles (Mt. Yotei, Hokkaido at z=14)
assert_eq!(web_mercator::angle_to_tile(140.8114, 42.8267, 14), (14600, 6031));
```

## Feature Flags

| Feature | Default | `#![no_std]` | Description |
| --- | :---: | :---: | --- |
| `std` | Yes | — | Enables `env`, `fs`, `sync`, `OneEuroFilter`, `exp_decay_lerp`, `haversine_distance_m`, and `f64` Web Mercator projections |
| `alloc` | via `std` | Yes (`alloc`) | Enables `Grid2<T>`, `vec_into_arrays`, `normalize_interstitial_cjk_spaces`, `sanitize_filename`, and `strip_bom/alloc` |
| `sugars` | No | Yes | Enables `drop-ok`, `drop-some`, `to-unit`, and `strip-bom` |
| `full` | No | — | Enables `std`, `sugars`, `si-unit-prefix`, `arithmetic-sign`, `retrieve`, `tia`, `write-to-file`, and `lonlat` |
| `drop-ok` | No | Yes | Re-exports [`drop_ok`](https://crates.io/crates/drop_ok) (`DropOk`) |
| `drop-some` | No | Yes | Re-exports [`drop_some`](https://crates.io/crates/drop_some) (`DropSome`) |
| `to-unit` | No | Yes | Re-exports [`to_unit`](https://crates.io/crates/to_unit) (`ToUnit`) |
| `strip-bom` | No | Yes | Re-exports [`strip_bom`](https://crates.io/crates/strip_bom) (`StripBom`, `StripBomOwned`, `StripBomMut`) |
| `si-unit-prefix` | No | Yes | Re-exports [`si_unit_prefix`](https://crates.io/crates/si-unit-prefix) (`SiUnitPrefix`) |
| `arithmetic-sign` | No | Yes | Re-exports [`arithmetic_sign`](https://crates.io/crates/arithmetic-sign) (`Sign`) |
| `retrieve` | No | Yes | Re-exports [`retrieve`](https://crates.io/crates/retrieve) proc-macros |
| `tia` | No | Yes | Re-exports [`tia`](https://crates.io/crates/tia) proc-macro |
| `write-to-file` | No | — | Re-exports [`write_to_file`](https://crates.io/crates/write-to-file) (`WriteToFile`) |
| `lonlat` | No | — | Re-exports [`lonlat`](https://crates.io/crates/lonlat) (`LonLat`, `LonLatAlt`) |

## License

- [MIT](LICENSE.md)

## Author

- USAGI.NETWORK / Usagi Ito <https://usagi.network> — Made in Sapporo, Hokkaido, Japan.
