/// max number of indents of [`MAX_CACHED_INDENT_SIZE`]
const MAX_CACHED_INDENT_LEVEL: usize = 20;
/// max indent level in spaces that are cached
const MAX_CACHED_INDENT_SIZE: usize = 8;

const fn bts_to_str(bytes: &'static [u8]) -> &'static str {
	match str::from_utf8(bytes) {
		Ok(s) => s,
		Err(_) => panic!("indent bytes must be ascii"),
	}
}

const TABS: &str = bts_to_str(&[b'\t'; MAX_CACHED_INDENT_LEVEL]);
const SPACES: &str =
	bts_to_str(&[b' '; MAX_CACHED_INDENT_LEVEL * MAX_CACHED_INDENT_SIZE]);

/// Returns the indent string for `nesting_level` levels of `indent_size`
/// spaces each (tabs if `indent_size` is 0), or `None` if it is too long
/// to be cached.
#[inline]
pub fn get_cached_indent_str(
	indent_size: u8,
	nesting_level: u32,
) -> Option<&'static str> {
	let nesting_level = nesting_level as usize;
	if indent_size == 0 {
		TABS.get(..nesting_level)
	} else {
		SPACES.get(..nesting_level.checked_mul(indent_size as usize)?)
	}
}

#[cfg(test)]
mod tests {
	use crate::indent_cache::{MAX_CACHED_INDENT_LEVEL, MAX_CACHED_INDENT_SIZE};

	use super::get_cached_indent_str;

	#[test]
	fn matches_repeated_units() {
		for indent_size in 0..=(MAX_CACHED_INDENT_SIZE as u8) {
			let unit = if indent_size == 0 {
				"\t".to_string()
			} else {
				" ".repeat(indent_size as usize)
			};
			for level in 0..=(MAX_CACHED_INDENT_LEVEL as u32) {
				assert_eq!(
					get_cached_indent_str(indent_size, level),
					Some(unit.repeat(level as usize).as_str()),
					"indent_size={indent_size} level={level}"
				);
			}
		}
	}

	#[test]
	fn too_deep_is_none() {
		assert_eq!(get_cached_indent_str(0, 21), None);
		assert_eq!(get_cached_indent_str(8, 21), None);
		assert_eq!(get_cached_indent_str(4, u32::MAX), None);
	}
}
