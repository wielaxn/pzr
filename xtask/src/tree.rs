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

/// Directories where Lua files are allowed.
const LUA_ALLOWED_PREFIXES: &[&str] = &["tools/oracle_mod/", "tests/"];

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
    if ext == "lua" && !LUA_ALLOWED_PREFIXES.iter().any(|p| path.starts_with(p)) {
        return Some("Lua file outside tools/oracle_mod/ and tests/".to_owned());
    }
    None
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

    #[test]
    fn lua_only_in_oracle_mod_and_tests() {
        assert!(check_path("tools/oracle_mod/main.lua").is_none());
        assert!(check_path("tests/compat/a.lua").is_none());
        assert!(check_path("crates/pz-lua/a.lua").is_some());
        assert!(check_path("tools/other/a.lua").is_some());
        assert!(check_path("mytests/a.lua").is_some());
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
