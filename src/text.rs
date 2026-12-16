//! String hygiene, const-generic fixed-arity optional splitting, Japanese/CJK interstitial space
//! normalization, and cross-platform filename sanitization.

#[cfg(feature = "alloc")]
use alloc::{string::String, vec::Vec};

/// Trims leading and trailing whitespace from `s` and returns `Some(trimmed)` only if non-empty.
///
/// ```rust
/// use usagi::text::non_empty_trimmed;
///
/// assert_eq!(non_empty_trimmed("  hello \n"), Some("hello"));
/// assert_eq!(non_empty_trimmed("   \t\r\n "), None);
/// ```
#[inline]
#[must_use]
pub fn non_empty_trimmed(s: &str) -> Option<&str> {
	let trimmed = s.trim();
	if trimmed.is_empty() { None } else { Some(trimmed) }
}

/// Extension methods on string slices for empty/whitespace hygiene.
pub trait StrExt {
	/// Returns `None` if `self` is empty (`""`), or `Some(self)` otherwise.
	fn none_if_empty(&self) -> Option<&str>;

	/// Trims leading and trailing whitespace and returns `None` if the result is empty.
	fn trimmed_non_empty(&self) -> Option<&str>;
}

impl StrExt for str {
	#[inline]
	fn none_if_empty(&self) -> Option<&str> {
		if self.is_empty() { None } else { Some(self) }
	}

	#[inline]
	fn trimmed_non_empty(&self) -> Option<&str> {
		non_empty_trimmed(self)
	}
}

/// Const-generic generalization of `split-optional`: splits `input` on `delimiter` into at most `N`
/// parts `[Option<&str>; N]` without trimming.
///
/// - Slot `0` is always `Some(...)` when `N >= 1`.
/// - Missing trailing segments become `None`.
/// - If `input` contains more than `N - 1` delimiters, the final slot `N - 1` holds the unsplit remainder.
///
/// ```rust
/// use usagi::text::split_n_optional;
///
/// assert_eq!(split_n_optional::<3>("a:b:c:d", ":"), [Some("a"), Some("b"), Some("c:d")]);
/// assert_eq!(split_n_optional::<3>("only", ":"), [Some("only"), None, None]);
/// ```
#[must_use]
pub fn split_n_optional<'a, const N: usize>(input: &'a str, delimiter: &str) -> [Option<&'a str>; N] {
	let mut out = [None; N];
	if N == 0 {
		return out;
	}
	let mut rest = Some(input);
	let mut i = 0;
	while i < N {
		let Some(current) = rest else {
			break;
		};
		if i + 1 == N {
			out[i] = Some(current);
			break;
		}
		if let Some((head, tail)) = current.split_once(delimiter) {
			out[i] = Some(head);
			rest = Some(tail);
		} else {
			out[i] = Some(current);
			rest = None;
		}
		i += 1;
	}
	out
}

/// Splits `input` on `delimiter` into at most `N` parts `[Option<&str>; N]`, trimming whitespace
/// around every matched segment when at least one `delimiter` is present.
///
/// ```rust
/// use usagi::text::split_n_trimmed;
///
/// assert_eq!(
///     split_n_trimmed::<3>(" host.local : 8080 : /api ", ":"),
///     [Some("host.local"), Some("8080"), Some("/api")]
/// );
/// assert_eq!(split_n_trimmed::<2>("single", ":"), [Some("single"), None]);
/// ```
#[must_use]
pub fn split_n_trimmed<'a, const N: usize>(input: &'a str, delimiter: &str) -> [Option<&'a str>; N] {
	let mut parts = split_n_optional::<N>(input, delimiter);
	if N >= 2 && parts[1].is_some() {
		for s in parts.iter_mut().flatten() {
			*s = s.trim();
		}
	}
	parts
}

/// Returns `true` if `c` belongs to a Japanese / CJK script block (Hiragana, Katakana,
/// CJK Unified Ideographs + Extension A, CJK compatibility/punctuation such as `ー`, or Halfwidth Katakana)
/// where word-tokenized spaces inserted by STT/OCR engines are unnatural.
#[inline]
#[must_use]
pub const fn is_cjk_script_for_spacing(c: char) -> bool {
	matches!(
		c,
		'\u{3005}'..='\u{3007}' // 々 〆 〇
			| '\u{3040}'..='\u{309F}' // Hiragana
			| '\u{30A0}'..='\u{30FF}' // Katakana (includes ー U+30FC)
			| '\u{3400}'..='\u{4DBF}' // CJK Unified Ideographs Extension A
			| '\u{4E00}'..='\u{9FFF}' // CJK Unified Ideographs
			| '\u{F900}'..='\u{FAFF}' // CJK Compatibility Ideographs
			| '\u{FF66}'..='\u{FF9F}' // Halfwidth Katakana
	)
}

/// Removes ASCII (`' '`) and ideographic (`'\u{3000}'`) spaces **only** when both the character
/// immediately before and the character immediately after the space run satisfy [`is_cjk_script_for_spacing`].
///
/// Spaces between Latin words, numbers, or at Japanese–English boundaries are preserved untouched.
/// Ideal for post-processing speech-to-text (Whisper / Vosk), OCR, and PDF text extraction.
///
/// ```rust
/// # #[cfg(feature = "alloc")]
/// # {
/// use usagi::text::normalize_interstitial_cjk_spaces;
///
/// assert_eq!(normalize_interstitial_cjk_spaces("実 は 今 誤 認識 に つい て"), "実は今誤認識について");
/// assert_eq!(normalize_interstitial_cjk_spaces("Rust と WebGL 1 で 地 形 を 描 画"), "Rust と WebGL 1 で地形を描画");
/// # }
/// ```
#[cfg(feature = "alloc")]
#[cfg_attr(docsrs, doc(cfg(feature = "alloc")))]
#[must_use]
pub fn normalize_interstitial_cjk_spaces(s: &str) -> String {
	if !s.contains(' ') && !s.contains('\u{3000}') {
		return String::from(s);
	}
	let chars: Vec<char> = s.chars().collect();
	let mut out = String::with_capacity(s.len());
	let mut i = 0;
	while i < chars.len() {
		let c = chars[i];
		if (c == ' ' || c == '\u{3000}') && i > 0 {
			let mut j = i;
			while j < chars.len() && (chars[j] == ' ' || chars[j] == '\u{3000}') {
				j += 1;
			}
			if j < chars.len() && is_cjk_script_for_spacing(chars[i - 1]) && is_cjk_script_for_spacing(chars[j]) {
				i = j;
				continue;
			}
		}
		out.push(c);
		i += 1;
	}
	out
}

/// Sanitizes `raw` into a safe single-component filename across Windows, macOS, and Linux:
///
/// 1. Replaces `/`, `\`, `:`, `*`, `?`, `"`, `<`, `>`, `|`, and control characters with `replacement` (defaulting to `'_'` if `replacement` itself is forbidden).
/// 2. Trims leading whitespace and trailing whitespace / ASCII periods (`.` — stripped/rejected by Win32).
/// 3. Prefixes `'_'` if the stem matches a Windows reserved device name (`CON`, `PRN`, `AUX`, `NUL`, `COM1`..=`COM9`, `LPT1`..=`LPT9`, case-insensitively, with or without an extension).
///
/// Returns `"_"` if the sanitized result would otherwise be empty.
///
/// ```rust
/// # #[cfg(feature = "alloc")]
/// # {
/// use usagi::text::sanitize_filename;
///
/// assert_eq!(sanitize_filename("  Tokyo:Bay/Map?.png. ", '_'), "Tokyo_Bay_Map_.png");
/// assert_eq!(sanitize_filename("CON.txt", '_'), "_CON.txt");
/// # }
/// ```
#[cfg(feature = "alloc")]
#[cfg_attr(docsrs, doc(cfg(feature = "alloc")))]
#[must_use]
pub fn sanitize_filename(raw: &str, replacement: char) -> String {
	let safe_rep = if is_forbidden_filename_char(replacement) || replacement == '.' || replacement == ' ' {
		'_'
	} else {
		replacement
	};

	let mapped: String = raw
		.trim_start()
		.chars()
		.map(|c| if is_forbidden_filename_char(c) { safe_rep } else { c })
		.collect();

	let trimmed = mapped.trim_end_matches([' ', '.']);
	if trimmed.is_empty() || trimmed == "." || trimmed == ".." {
		return String::from("_");
	}

	let stem = trimmed.split('.').next().unwrap_or(trimmed);
	if is_windows_reserved_device_name(stem) {
		let mut prefixed = String::with_capacity(trimmed.len() + 1);
		prefixed.push('_');
		prefixed.push_str(trimmed);
		prefixed
	} else {
		String::from(trimmed)
	}
}

#[cfg(feature = "alloc")]
#[inline]
const fn is_forbidden_filename_char(c: char) -> bool {
	matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') || c.is_control()
}

#[cfg(feature = "alloc")]
fn is_windows_reserved_device_name(stem: &str) -> bool {
	let bytes = stem.as_bytes();
	match bytes.len() {
		3 => {
			stem.eq_ignore_ascii_case("CON")
				|| stem.eq_ignore_ascii_case("PRN")
				|| stem.eq_ignore_ascii_case("AUX")
				|| stem.eq_ignore_ascii_case("NUL")
		}
		4 => {
			let prefix = &stem[..3];
			let digit = bytes[3];
			(prefix.eq_ignore_ascii_case("COM") || prefix.eq_ignore_ascii_case("LPT")) && (b'1'..=b'9').contains(&digit)
		}
		_ => false,
	}
}
