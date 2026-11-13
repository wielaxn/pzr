//! Where the Bink runtime is: the install's `natives` folder (spec/ui/video.md VD2).

use std::path::{Path, PathBuf};

/// The runtime's place below the install.
pub const LIBRARY_BELOW_INSTALL: &str = "natives/libBink2x64.so";
/// A test hook: the path of the library to load instead of the install's, so that a run can point the loader at a missing file and see the fallback
/// (spec/ui/video.md measurement plan item 4).
pub const LIBRARY_OVERRIDE_VARIABLE: &str = "PZR_VIDEO_LIBRARY";

/// The library to load for `install`: the file the test hook names, else the install's own.
pub fn library_path(install: &Path) -> PathBuf {
	library_path_with(install, std::env::var(LIBRARY_OVERRIDE_VARIABLE).ok().as_deref())
}

/// [`library_path`] with the hook's value given.
pub fn library_path_with(
	install: &Path,
	override_path: Option<&str>,
) -> PathBuf {
	match override_path {
		Some(path) if !path.is_empty() => PathBuf::from(path),
		_ => install.join(LIBRARY_BELOW_INSTALL),
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_install_has_the_library_unless_the_hook_names_another() {
		let install = Path::new("/game");
		assert_eq!(library_path_with(install, None), Path::new("/game/natives/libBink2x64.so"));
		assert_eq!(library_path_with(install, Some("")), Path::new("/game/natives/libBink2x64.so"));
		assert_eq!(library_path_with(install, Some("/nowhere.so")), Path::new("/nowhere.so"));
	}
}
