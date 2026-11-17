//! What makes a folder the game's install: it holds the game's jar and a `media` folder (spec PM6.5 step 1).

use std::path::{Path, PathBuf};

use crate::file_view::{DiskFiles, FileView};

/// The jar every install folder holds.
pub const INSTALL_JAR: &str = "projectzomboid.jar";
/// The folder of game files every install holds.
pub const INSTALL_MEDIA: &str = "media";
/// On Linux the record's folder holds the install one level down, in this folder (measured on the lead's machine, 2026-11-16).
const NESTED_INSTALL_FOLDER: &str = "projectzomboid";

/// Which of the two parts of an install a folder has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Structure {
	pub has_jar: bool,
	pub has_media: bool,
}

impl Structure {
	/// Whether the folder is an install.
	pub fn is_complete(self) -> bool {
		self.has_jar && self.has_media
	}
}

/// Looks for the jar and the `media` folder in `folder`.
pub fn check_structure(view: &dyn FileView, folder: &Path) -> Structure {
	Structure {
		has_jar: view.is_file(&folder.join(INSTALL_JAR)),
		has_media: view.is_dir(&folder.join(INSTALL_MEDIA)),
	}
}

/// The path of the jar inside an install folder.
pub fn jar_path(folder: &Path) -> PathBuf {
	folder.join(INSTALL_JAR)
}

/// The install folder inside the folder Steam names (`steamapps/common/<installdir>`): that folder itself, or the one nested in it
/// that the Linux package uses. When neither is an install the named folder is returned, so the check names what is missing there.
pub fn install_folder_in(view: &dyn FileView, named_folder: &Path) -> PathBuf {
	let nested = named_folder.join(NESTED_INSTALL_FOLDER);
	[named_folder.to_path_buf(), nested]
		.into_iter()
		.find(|folder| check_structure(view, folder).is_complete())
		.unwrap_or_else(|| named_folder.to_path_buf())
}

/// The working folder, when it holds the game's jar and its `media` folder: the stock's programs start in the install folder, so a
/// tool that starts ours there passes no install (spec CL55).
pub fn working_folder_install() -> Option<PathBuf> {
	let here = std::env::current_dir().ok()?;
	check_structure(&DiskFiles, &here)
		.is_complete()
		.then_some(here)
}
