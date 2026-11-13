//! A text file that is emptied and restarted when a write would pass its size limit (spec LG21).

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// The file the previous segment moves to, next to the file, when the extension is on.
const PREVIOUS_SEGMENT_SUFFIX: &str = ".old";

/// A file written one line at a time. At the limit it is emptied and the write goes on at its start; the stock keeps no copy.
#[derive(Debug)]
pub struct LimitedFile {
	path: PathBuf,
	file: File,
	size: u64,
	limit: u64,
	keep_previous_segment: bool,
}

impl LimitedFile {
	/// Creates the file (emptying an old one) with a limit in bytes. With `keep_previous_segment` a restart moves the full file to
	/// `<name>.old` instead of dropping it.
	pub fn create(path: &Path, limit: u64, keep_previous_segment: bool) -> io::Result<LimitedFile> {
		let file = open_empty(path)?;
		Ok(LimitedFile {
			path: path.to_owned(),
			file,
			size: 0,
			limit,
			keep_previous_segment,
		})
	}

	/// Appends `text` and a line break, restarting the file first when that would pass the limit.
	pub fn write_line(&mut self, text: &str) -> io::Result<()> {
		let needed = text.len() as u64 + 1;
		if self.size > 0 && self.size + needed > self.limit {
			self.restart()?;
		}
		let mut line = String::with_capacity(text.len() + 1);
		line.push_str(text);
		line.push('\n');
		self.file.write_all(line.as_bytes())?;
		self.size += needed;
		Ok(())
	}

	/// The bytes in the file now.
	pub fn size(&self) -> u64 {
		self.size
	}

	fn restart(&mut self) -> io::Result<()> {
		// pzr:ext D242 the full console file may be kept as <name>.old when it restarts; off by default, the stock keeps nothing
		if self.keep_previous_segment {
			fs::rename(&self.path, previous_segment_path(&self.path))?;
		}
		self.file = open_empty(&self.path)?;
		self.size = 0;
		Ok(())
	}
}

fn open_empty(path: &Path) -> io::Result<File> {
	OpenOptions::new()
		.create(true)
		.write(true)
		.truncate(true)
		.open(path)
}

fn previous_segment_path(path: &Path) -> PathBuf {
	let mut name = path.as_os_str().to_owned();
	name.push(PREVIOUS_SEGMENT_SUFFIX);
	PathBuf::from(name)
}

#[cfg(test)]
mod tests {
	use super::*;

	/// A folder of the test's own that is removed when the test ends.
	struct Scratch(PathBuf);

	impl Scratch {
		fn join(&self, name: &str) -> PathBuf {
			self.0.join(name)
		}
	}

	impl Drop for Scratch {
		fn drop(&mut self) {
			let _ = fs::remove_dir_all(&self.0);
		}
	}

	fn scratch(name: &str) -> Scratch {
		let dir =
			std::env::temp_dir().join(format!("pz-log-limited-{name}-{}", std::process::id()));
		let _ = fs::remove_dir_all(&dir);
		fs::create_dir_all(&dir).unwrap();
		Scratch(dir)
	}

	#[test]
	fn a_file_below_the_limit_keeps_every_line() {
		let dir = scratch("below");
		let mut file = LimitedFile::create(&dir.join("a.txt"), 100, false).unwrap();
		file.write_line("one").unwrap();
		file.write_line("two").unwrap();
		assert_eq!(fs::read_to_string(dir.join("a.txt")).unwrap(), "one\ntwo\n");
	}

	#[test]
	fn at_the_limit_the_file_is_emptied_and_restarts() {
		let dir = scratch("limit");
		let mut file = LimitedFile::create(&dir.join("a.txt"), 10, false).unwrap();
		file.write_line("aaaa").unwrap(); // 5 bytes
		file.write_line("bbbb").unwrap(); // 10 bytes: fits
		file.write_line("cccc").unwrap(); // would pass 10: restart
		assert_eq!(fs::read_to_string(dir.join("a.txt")).unwrap(), "cccc\n");
		assert!(!dir.join("a.txt.old").exists());
	}

	#[test]
	fn the_previous_segment_is_kept_when_asked() {
		let dir = scratch("keep");
		let mut file = LimitedFile::create(&dir.join("a.txt"), 10, true).unwrap();
		for text in ["aaaa", "bbbb", "cccc"] {
			file.write_line(text).unwrap();
		}
		assert_eq!(
			fs::read_to_string(dir.join("a.txt.old")).unwrap(),
			"aaaa\nbbbb\n"
		);
		assert_eq!(fs::read_to_string(dir.join("a.txt")).unwrap(), "cccc\n");
	}

	#[test]
	fn creating_empties_an_old_file() {
		let dir = scratch("create");
		fs::write(dir.join("a.txt"), "old\n").unwrap();
		let file = LimitedFile::create(&dir.join("a.txt"), 100, false).unwrap();
		assert_eq!(file.size(), 0);
		assert_eq!(fs::read_to_string(dir.join("a.txt")).unwrap(), "");
	}
}
