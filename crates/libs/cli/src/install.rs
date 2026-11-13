//! The install folder, when the program starts inside it (spec CL55): the stock's programs start in the install folder, so a tool that
//! starts ours there passes no install.

use std::path::PathBuf;

/// The jar every install folder holds.
const INSTALL_JAR: &str = "projectzomboid.jar";
/// The folder of game files every install holds.
const INSTALL_MEDIA: &str = "media";

/// The working folder, when it holds the game's jar and its `media` folder.
pub fn working_folder_install() -> Option<PathBuf> {
	let here = std::env::current_dir().ok()?;
	is_install_folder(&here).then_some(here)
}

fn is_install_folder(folder: &std::path::Path) -> bool {
	folder.join(INSTALL_JAR).is_file() && folder.join(INSTALL_MEDIA).is_dir()
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_folder_with_the_jar_and_media_is_an_install() {
		let folder = std::env::temp_dir().join(format!("pz-cli-install-{}", std::process::id()));
		let _ = std::fs::remove_dir_all(&folder);
		std::fs::create_dir_all(folder.join("media")).expect("a scratch folder");
		assert!(!is_install_folder(&folder));
		std::fs::write(folder.join("projectzomboid.jar"), b"").expect("the jar");
		assert!(is_install_folder(&folder));
		let _ = std::fs::remove_dir_all(&folder);
	}
}
