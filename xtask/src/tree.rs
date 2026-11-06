//! The public-tree check: rejects game material in files that git tracks or would track.

/// Extensions of game assets and binaries that must never be in the tree.
const BANNED_EXTENSIONS: &[&str] = &[
	"jar",
	"class",
	"so",
	"dll",
	"dylib",
	"pack",
	"bank",
	"fsb",
	"fbx",
	"x",
	"bik",
	"ogg",
	"wav",
	"mp3",
	"ttf",
	"otf",
	"dat",
	"lotheader",
	"lotpack",
];

/// The new tree (`crates1/`, docs/design/ecs.md 12.2) lays its crates out in groups; its engine Lua sits in a crate's `lua/` folder.
const NEW_TREE_ROOT: &str = "crates1";

/// Directories where Lua files are allowed.
const LUA_ALLOWED_PREFIXES: &[&str] = &["tools/oracle_mod/", "tests/"];

/// The first line of every engine script file, the Lua the engine itself ships under `crates/<crate>/lua/`. The same
/// text as `ENGINE_SCRIPT_MARKER` in `crates/lua/src/engine_script.rs` (a test here keeps them equal).
pub const ENGINE_SCRIPT_MARKER: &str =
	"-- pzr engine script (written for this project; not game material)";

/// Where the engine's own Lua lives: `crates/<crate>/lua/`, at any depth below it.
const ENGINE_LUA_ROOT: &str = "crates";
const ENGINE_LUA_FOLDER: &str = "lua";
/// The parts of such a path: `crates`, the crate, `lua`, and at least the file.
const ENGINE_LUA_MIN_PARTS: usize = 4;

/// Markers of decompiled game source. Built with `concat!` so this file does not match itself.
pub const SOURCE_MARKERS: &[&str] = &[concat!("package", " zombie"), concat!("import", " zombie.")];

/// Text files larger than this are not scanned for markers.
pub const MAX_SCAN_BYTES: u64 = 8 * 1024 * 1024;

/// Checks a repository-relative path (forward slashes). Returns the reason it is rejected.
pub fn check_path(path: &str) -> Option<String> {
	if path.split('/').any(|c| c == ".local") {
		return Some("path is under .local/".to_owned());
	}
	let file = path.rsplit('/').next().unwrap_or(path);
	let ext = file.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase())?;
	if BANNED_EXTENSIONS.contains(&ext.as_str()) {
		return Some(format!("game-material extension `.{ext}`"));
	}
	if ext == "lua" && !lua_is_allowed_at(path) {
		return Some("Lua file outside tools/oracle_mod/, tests/ and crates/*/lua/".to_owned());
	}
	None
}

fn lua_is_allowed_at(path: &str) -> bool {
	LUA_ALLOWED_PREFIXES.iter().any(|p| path.starts_with(p)) || is_engine_lua_path(path)
}

/// True for a path of the engine's own Lua: a `.lua` file below `crates/<crate>/lua/` (old tree) or below the `lua/` folder
/// of a crate of the new tree. Such a file is allowed only when [`check_engine_script`] accepts its content.
pub fn is_engine_lua_path(path: &str) -> bool {
	let parts: Vec<&str> = path.split('/').collect();
	let is_lua_file = parts
		.last()
		.and_then(|file| file.rsplit_once('.'))
		.is_some_and(|(_, ext)| ext.eq_ignore_ascii_case("lua"));
	is_lua_file && (is_old_tree_lua_folder(&parts) || is_new_tree_lua_folder(&parts))
}

fn is_old_tree_lua_folder(parts: &[&str]) -> bool {
	parts.len() >= ENGINE_LUA_MIN_PARTS
		&& parts[0] == ENGINE_LUA_ROOT
		&& parts[2] == ENGINE_LUA_FOLDER
}

/// The position of a crate's `lua` folder in the new tree: the crate folders are `crates1/core`, `crates1/store`,
/// `crates1/{libs,apps}/<crate>` and `crates1/plugins/<group>/<crate>`.
fn new_tree_lua_folder_index(group: &str) -> Option<usize> {
	match group {
		"core" | "store" => Some(2),
		"libs" | "apps" => Some(3),
		"plugins" => Some(4),
		_ => None,
	}
}

fn is_new_tree_lua_folder(parts: &[&str]) -> bool {
	if parts.len() < 3 || parts[0] != NEW_TREE_ROOT {
		return false;
	}
	new_tree_lua_folder_index(parts[1])
		.is_some_and(|index| parts.len() > index + 1 && parts[index] == ENGINE_LUA_FOLDER)
}

/// Checks the content of an engine script file: its first line must be exactly [`ENGINE_SCRIPT_MARKER`].
pub fn check_engine_script(bytes: &[u8]) -> Option<String> {
	let marker = ENGINE_SCRIPT_MARKER.as_bytes();
	let has_marker_line = bytes.starts_with(marker) && bytes.get(marker.len()) == Some(&b'\n');
	(!has_marker_line).then(|| "engine script without the marker line as its first line".to_owned())
}

/// Checks file content. Binary files (containing a NUL byte) are skipped.
pub fn check_content(bytes: &[u8]) -> Option<String> {
	if bytes.contains(&0) {
		return None;
	}
	let text = String::from_utf8_lossy(bytes);
	SOURCE_MARKERS
		.iter()
		.find(|m| text.contains(**m))
		.map(|m| format!("contains decompiled-source marker `{m}`"))
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn rejects_game_extensions_in_any_case() {
		assert!(check_path("crates/pz-data/foo.jar").is_some());
		assert!(check_path("a/b/Sound.OGG").is_some());
		assert!(check_path("a/model.x").is_some());
		assert!(check_path("a/save.lotpack").is_some());
	}

	#[test]
	fn accepts_ordinary_files() {
		assert!(check_path("crates/pz-core/src/lib.rs").is_none());
		assert!(check_path("Cargo.toml").is_none());
		assert!(check_path("docs/x.md").is_none());
		assert!(check_path("Makefile").is_none());
		assert!(check_path("docs/box.xml").is_none());
	}

	#[test]
	fn rejects_anything_under_local() {
		assert!(check_path(".local/golden/run1.json").is_some());
		assert!(check_path("nested/.local/x.txt").is_some());
		assert!(check_path("docs/local/x.txt").is_none());
	}

	const MARKER_LINE: &str = "-- pzr engine script (written for this project; not game material)";

	#[test]
	fn lua_only_in_oracle_mod_and_tests() {
		assert!(check_path("tools/oracle_mod/main.lua").is_none());
		assert!(check_path("tests/compat/a.lua").is_none());
		assert!(check_path("crates/pz-lua/a.lua").is_some());
		assert!(check_path("tools/other/a.lua").is_some());
		assert!(check_path("mytests/a.lua").is_some());
	}

	#[test]
	fn lua_is_allowed_below_a_crates_lua_folder() {
		assert!(check_path("crates/lua/lua/failure_report.lua").is_none());
		assert!(check_path("crates/lua-api/lua/library_shim.lua").is_none());
		assert!(check_path("crates/lua/lua/tests/vm/case.lua").is_none());
		assert!(check_path("crates/lua/lua/Shim.LUA").is_none());
	}

	#[test]
	fn lua_is_rejected_next_to_but_not_in_a_crates_lua_folder() {
		assert!(check_path("crates/lua/a.lua").is_some());
		assert!(check_path("crates/lua/src/a.lua").is_some());
		assert!(check_path("crates/lua/tests/a.lua").is_some());
		assert!(check_path("crates/lua/luax/a.lua").is_some());
		assert!(check_path("crates/lua/lua.lua").is_some());
		assert!(check_path("crates/lua/sub/lua/a.lua").is_some());
		assert!(check_path("crates/lua/examples/lua/a.lua").is_some());
		assert!(check_path("lua/lua/a.lua").is_some());
		assert!(check_path("xtask/lua/a.lua").is_some());
		assert!(check_path("spikes/lua-load/lua/a.lua").is_some());
	}

	#[test]
	fn lua_is_allowed_below_a_new_tree_crates_lua_folder() {
		assert!(check_path("crates1/core/lua/a.lua").is_none());
		assert!(check_path("crates1/libs/lua/lua/boot/a.lua").is_none());
		assert!(check_path("crates1/plugins/core/lua/lua/a.lua").is_none());
		assert!(check_path("crates1/plugins/simulation/zombies/lua/tests/a.lua").is_none());
		assert!(check_path("crates1/apps/client/lua/a.lua").is_none());
	}

	#[test]
	fn lua_is_rejected_elsewhere_in_the_new_tree() {
		assert!(check_path("crates1/libs/lua/a.lua").is_some());
		assert!(check_path("crates1/libs/lua/src/a.lua").is_some());
		assert!(check_path("crates1/plugins/core/lua/a.lua").is_some());
		assert!(check_path("crates1/plugins/lua/a.lua").is_some());
		assert!(check_path("crates1/other/lua/a.lua").is_some());
		assert!(check_path("crates1/a.lua").is_some());
		assert!(check_path("crates1/core/src/lua/a.lua").is_some());
		assert!(check_path("crates1/xtask/lua/a.lua").is_some());
	}

	#[test]
	fn new_tree_engine_lua_paths_are_found_by_folder_and_extension() {
		assert!(is_engine_lua_path("crates1/core/lua/a.lua"));
		assert!(is_engine_lua_path(
			"crates1/plugins/core/lua/lua/deep/a.lua"
		));
		assert!(!is_engine_lua_path("crates1/plugins/core/lua/a.lua"));
		assert!(!is_engine_lua_path("crates1/core/lua/a.txt"));
	}

	#[test]
	fn other_files_below_a_crates_lua_folder_keep_their_old_rules() {
		assert!(check_path("crates/lua/lua/notes.md").is_none());
		assert!(check_path("crates/lua/lua/a.jar").is_some());
		assert!(check_path("crates/lua/lua/.local/a.lua").is_some());
	}

	#[test]
	fn engine_lua_paths_are_found_by_folder_and_extension() {
		assert!(is_engine_lua_path("crates/lua/lua/a.lua"));
		assert!(is_engine_lua_path("crates/lua/lua/deep/er/a.lua"));
		assert!(!is_engine_lua_path("crates/lua/lua/a.txt"));
		assert!(!is_engine_lua_path("crates/lua/lua/lua"));
		assert!(!is_engine_lua_path("crates/lua/a.lua"));
		assert!(!is_engine_lua_path("tests/a.lua"));
		assert!(!is_engine_lua_path("tools/oracle_mod/lua/a.lua"));
	}

	#[test]
	fn an_engine_script_with_the_marker_line_is_accepted() {
		let text = format!("{MARKER_LINE}\nlocal x = 1\n");
		assert!(check_engine_script(text.as_bytes()).is_none());
		let marker_only = format!("{MARKER_LINE}\n");
		assert!(check_engine_script(marker_only.as_bytes()).is_none());
		let blank_after = format!("{MARKER_LINE}\n\nlocal x = 1\n");
		assert!(check_engine_script(blank_after.as_bytes()).is_none());
	}

	#[test]
	fn an_engine_script_without_the_marker_line_is_rejected() {
		assert!(check_engine_script(b"").is_some());
		assert!(check_engine_script(b"local x = 1\n").is_some());
		assert!(check_engine_script(b"-- some other comment\nlocal x = 1\n").is_some());
		let second_line = format!("local x = 1\n{MARKER_LINE}\n");
		assert!(check_engine_script(second_line.as_bytes()).is_some());
		let blank_first = format!("\n{MARKER_LINE}\n");
		assert!(check_engine_script(blank_first.as_bytes()).is_some());
	}

	#[test]
	fn the_marker_must_be_the_whole_first_line() {
		let longer = format!("{MARKER_LINE} extra\nlocal x = 1\n");
		assert!(check_engine_script(longer.as_bytes()).is_some());
		let shorter = MARKER_LINE.trim_end_matches("material)");
		assert!(check_engine_script(format!("{shorter}\n").as_bytes()).is_some());
		let no_line_end = MARKER_LINE.as_bytes();
		assert!(check_engine_script(no_line_end).is_some());
		let carriage_return = format!("{MARKER_LINE}\r\nlocal x = 1\n");
		assert!(check_engine_script(carriage_return.as_bytes()).is_some());
	}

	#[test]
	fn an_engine_script_is_still_scanned_for_decompiled_source() {
		let text = format!("{MARKER_LINE}\n-- {}\n", SOURCE_MARKERS[0]);
		assert!(check_engine_script(text.as_bytes()).is_none());
		assert!(check_content(text.as_bytes()).is_some());
	}

	#[test]
	fn the_marker_equals_the_one_the_engine_embeds() {
		let engine_source = include_str!("../../crates/lua/src/engine_script.rs");
		assert!(engine_source.contains(&format!("\"{ENGINE_SCRIPT_MARKER}\"")));
	}

	#[test]
	fn detects_markers_in_text_only() {
		let hit = format!("{}\n\nclass A {{}}", SOURCE_MARKERS[0]);
		assert!(check_content(hit.as_bytes()).is_some());
		let hit = format!("x\n{}Foo;", SOURCE_MARKERS[1]);
		assert!(check_content(hit.as_bytes()).is_some());
		let mut binary = SOURCE_MARKERS[0].as_bytes().to_vec();
		binary.push(0);
		assert!(check_content(&binary).is_none());
	}
}
