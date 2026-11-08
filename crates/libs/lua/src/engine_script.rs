//! Lua text the engine itself ships (its shims and rule scripts), compiled into the binary from `.lua` files.
//!
//! Each file lives in `crates/<crate>/lua/` and starts with one marker line that tells the repository check the file
//! is the project's own. [`engine_script`] drops that line, so the chunk the VM sees is the text below it and the
//! line numbers in its error messages and tracebacks stay what they were when the text was held in Rust. A line `n`
//! of a chunk is line `n + 1` of its file.
//!
//! ```text
//! const SHIM: &str = pz_lua::engine_script(include_str!("../../lua/library_shim.lua"));
//! ```

/// The first line of every engine script file. `cargo xtask check-tree` accepts a `.lua` file under `crates/` only
/// when it starts with this exact line.
pub const ENGINE_SCRIPT_MARKER: &str =
	"-- pzr engine script (written for this project; not game material)";

const LINE_END: u8 = b'\n';

/// The text of an engine script file without its marker line. Evaluated at compile time when used for a constant,
/// so a file without the marker line fails the build.
pub const fn engine_script(file_text: &'static str) -> &'static str {
	let file = file_text.as_bytes();
	assert!(
		starts_with_marker_line(file),
		"an engine script must start with the marker line"
	);
	let (_marker_line, script) = file.split_at(ENGINE_SCRIPT_MARKER.len() + 1);
	match core::str::from_utf8(script) {
		Ok(text) => text,
		Err(_) => panic!("an engine script must be UTF-8 text"),
	}
}

const fn starts_with_marker_line(file: &[u8]) -> bool {
	let marker = ENGINE_SCRIPT_MARKER.as_bytes();
	if file.len() <= marker.len() || file[marker.len()] != LINE_END {
		return false;
	}
	let mut at = 0;
	while at < marker.len() {
		if file[at] != marker[at] {
			return false;
		}
		at += 1;
	}
	true
}

#[cfg(test)]
mod tests {
	use super::*;

	const WITH_MARKER: &str = concat!(
		"-- pzr engine script (written for this project; not game material)\n",
		"local x = 1\n"
	);

	#[test]
	fn the_marker_line_is_dropped_and_the_rest_kept() {
		assert_eq!(engine_script(WITH_MARKER), "local x = 1\n");
	}

	#[test]
	fn a_blank_line_after_the_marker_is_kept() {
		const TEXT: &str = concat!(
			"-- pzr engine script (written for this project; not game material)\n",
			"\nlocal x = 1\n"
		);
		assert_eq!(engine_script(TEXT), "\nlocal x = 1\n");
	}

	#[test]
	fn the_marker_alone_leaves_an_empty_script() {
		const TEXT: &str = "-- pzr engine script (written for this project; not game material)\n";
		assert_eq!(engine_script(TEXT), "");
	}

	#[test]
	#[should_panic(expected = "marker line")]
	fn a_file_without_the_marker_is_refused() {
		engine_script("local x = 1\n");
	}

	#[test]
	#[should_panic(expected = "marker line")]
	fn a_marker_followed_by_more_text_on_its_line_is_refused() {
		engine_script(concat!(
			"-- pzr engine script (written for this project; not game material) extra\n",
			"local x = 1\n"
		));
	}

	#[test]
	#[should_panic(expected = "marker line")]
	fn a_marker_with_no_line_end_is_refused() {
		engine_script(ENGINE_SCRIPT_MARKER);
	}
}
