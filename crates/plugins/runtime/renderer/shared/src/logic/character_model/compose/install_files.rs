//! Finding a file of the install by a name whose letter case may differ from the file's (the data names files in a different case than the
//! disk, and the disk of a Linux machine is case sensitive).

use std::path::{Path, PathBuf};

/// The file below `root` that `relative` names, comparing each folder and the file name without regard to case; `None` when there is none.
pub fn find_file(
	root: &Path,
	relative: &str,
) -> Option<PathBuf> {
	let mut path = root.to_path_buf();
	for part in relative.split(['/', '\\']).filter(|part| !part.is_empty()) {
		path = child_named(&path, part)?;
	}
	path.is_file().then_some(path)
}

fn child_named(
	folder: &Path,
	name: &str,
) -> Option<PathBuf> {
	let exact = folder.join(name);
	if exact.exists() {
		return Some(exact);
	}
	std::fs::read_dir(folder)
		.ok()?
		.flatten()
		.find(|entry| entry.file_name().to_string_lossy().eq_ignore_ascii_case(name))
		.map(|entry| entry.path())
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_name_in_another_case_finds_the_file() {
		let root = std::env::temp_dir().join(format!("pz-find-file-{}", std::process::id()));
		let folder = root.join("Media").join("Textures");
		std::fs::create_dir_all(&folder).unwrap();
		std::fs::write(folder.join("Chest.PNG"), b"x").unwrap();
		assert!(find_file(&root, "media/textures/chest.png").is_some());
		assert!(find_file(&root, "media\\textures\\CHEST.png").is_some());
		assert!(find_file(&root, "media/textures/Head.png").is_none());
		std::fs::remove_dir_all(&root).unwrap();
	}
}
