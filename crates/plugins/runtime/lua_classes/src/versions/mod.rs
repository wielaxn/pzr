//! The builds this crate describes, named in one place: the base class set is the pinned build; a version profile
//! (`profile`) is a layer over it for another patch.
//!
//! The base folder holds the hand-written classes of the pinned build and its commit (`research-lock.json`:
//! 42.22.0, e013dbb529). A Rust module name cannot start with a digit, so the folder reads `b<major>_<minor>_<patch>_<commit>`; `lib.rs`
//! mounts it from `src/versions/` as [`crate::classes`] with one `#[path]` line, and `tests/class_files.rs` checks that the folder named here exists. A port
//! of the base to a newer build renames the folder and changes the constants here.

/// The folder under `src/versions/` that holds the base class set.
pub const BASE_FOLDER: &str = "b42_22_0_e013dbb529";

/// The game version of the base as `major * 1000 + minor`, the number mod version bounds are compared as (`mod.info`'s
/// `versionMin` and `versionMax`, `spec/mods/load-rules.md`).
pub const BASE_VERSION: i32 = 42_022;

/// The surface list of the base build, in the folder of the install's API lists (`.local/lua-api/`).
pub const BASE_SURFACE_FILE: &str = "surface.txt";

/// A game version number as the text of a version folder or a bound (`42_024` is `42.24`).
pub fn version_text(version: i32) -> String {
	format!("{}.{}", version / 1000, version % 1000)
}

/// The name of the surface list file of a profile's build: `surface-42.24.txt`. A profile that has no such file uses the base list
/// with its own changes laid over it.
pub fn surface_file_of(version: i32) -> String {
	format!("surface-{}.txt", version_text(version))
}
