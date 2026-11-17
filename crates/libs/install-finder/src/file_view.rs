//! The read-only view of a disk that the finder works through, so that a fixture tree stands in for a real machine.
//! Nothing here writes, and nothing starts a program.

use std::path::{Path, PathBuf};

/// What a stat of a file tells: its size and its modification time in whole seconds since the Unix epoch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileStat {
	pub size_bytes: u64,
	pub modified_secs: u64,
}

/// A read-only disk: the questions the finder asks of files and folders.
pub trait FileView {
	/// Whether `path` is a folder (a link to a folder counts).
	fn is_dir(&self, path: &Path) -> bool;
	/// Whether `path` is a file (a link to a file counts).
	fn is_file(&self, path: &Path) -> bool;
	/// The text of a small file, or `None` when it is missing or unreadable.
	fn read_text(&self, path: &Path) -> Option<String>;
	/// The size and modification time of a file, or `None` when it is missing.
	fn stat(&self, path: &Path) -> Option<FileStat>;
	/// The path with every link resolved, or `None` when it does not exist; two names of one folder give one answer.
	fn real_path(&self, path: &Path) -> Option<PathBuf>;
	/// The SHA-256 of a whole file as 64 lower-case hex digits, or `None` when it is unreadable.
	fn sha256_hex(&self, path: &Path) -> Option<String>;
}

/// The real disk, read only.
#[derive(Debug, Clone, Copy, Default)]
pub struct DiskFiles;

impl FileView for DiskFiles {
	fn is_dir(&self, path: &Path) -> bool {
		path.is_dir()
	}

	fn is_file(&self, path: &Path) -> bool {
		path.is_file()
	}

	fn read_text(&self, path: &Path) -> Option<String> {
		std::fs::read_to_string(path).ok()
	}

	fn stat(&self, path: &Path) -> Option<FileStat> {
		let metadata = std::fs::metadata(path).ok()?;
		let modified = metadata.modified().ok()?;
		let modified_secs = modified
			.duration_since(std::time::UNIX_EPOCH)
			.ok()?
			.as_secs();
		Some(FileStat {
			size_bytes: metadata.len(),
			modified_secs,
		})
	}

	fn real_path(&self, path: &Path) -> Option<PathBuf> {
		std::fs::canonicalize(path).ok()
	}

	fn sha256_hex(&self, path: &Path) -> Option<String> {
		let bytes = std::fs::read(path).ok()?;
		Some(pz_core::hash::sha256_hex(&bytes))
	}
}
