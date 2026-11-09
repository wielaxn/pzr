//! Reading an option file that may not exist, and writing one so that a crash never leaves half a file.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use crate::types::option_error::OptionsError;

/// The text of a file, or nothing when the file does not exist (the options are then the defaults, as the stock's first start).
pub fn read_if_present(path: &Path) -> Result<Option<String>, OptionsError> {
	match fs::read_to_string(path) {
		Ok(text) => Ok(Some(text)),
		Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
		Err(error) => Err(file_error(path, &error)),
	}
}

/// Writes `text` to `path` through a temporary file in the same folder and a rename, creating the folder when it is missing.
pub fn write_atomically(
	path: &Path,
	text: &str,
) -> Result<(), OptionsError> {
	if let Some(folder) = path.parent().filter(|folder| !folder.as_os_str().is_empty()) {
		fs::create_dir_all(folder).map_err(|error| file_error(folder, &error))?;
	}
	let temporary = temporary_name(path);
	fs::write(&temporary, text).map_err(|error| file_error(&temporary, &error))?;
	fs::rename(&temporary, path).map_err(|error| {
		let _ = fs::remove_file(&temporary);
		file_error(path, &error)
	})
}

fn temporary_name(path: &Path) -> std::path::PathBuf {
	let mut name = path.file_name().map(|name| name.to_os_string()).unwrap_or_default();
	name.push(".pzr-tmp");
	path.with_file_name(name)
}

fn file_error(
	path: &Path,
	error: &std::io::Error,
) -> OptionsError {
	OptionsError::File {
		path: path.display().to_string(),
		reason: error.to_string(),
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn scratch(name: &str) -> std::path::PathBuf {
		let folder =
			std::env::temp_dir().join(format!("pz-options-io-{}-{name}", std::process::id()));
		let _ = fs::remove_dir_all(&folder);
		folder
	}

	#[test]
	fn a_missing_file_reads_as_nothing_and_a_written_one_reads_back() {
		let folder = scratch("roundtrip");
		let file = folder.join("deep").join("options.ini");
		assert_eq!(read_if_present(&file), Ok(None));
		write_atomically(&file, "version=8").expect("the write");
		assert_eq!(read_if_present(&file), Ok(Some("version=8".to_owned())));
		assert!(
			!folder.join("deep").join("options.ini.pzr-tmp").exists(),
			"no temporary file is left"
		);
		fs::remove_dir_all(&folder).ok();
	}

	#[test]
	fn a_write_replaces_the_old_file_whole() {
		let folder = scratch("replace");
		let file = folder.join("options.ini");
		write_atomically(&file, "a long first text").expect("first");
		write_atomically(&file, "short").expect("second");
		assert_eq!(fs::read_to_string(&file).expect("read"), "short");
		fs::remove_dir_all(&folder).ok();
	}
}
