//! A fixture disk held in memory: files with bytes and modification times, folders, and links. Tests of the finder (and of the
//! tasks that build on it) describe a whole machine with it, with made-up files only.
//!
//! Paths compare with `\` read as `/`, so a Windows-style path in a fixture works on any host.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::file_view::{DriveFolder, FileStat, FileView};

/// The most links followed for one path, so a loop of links ends.
const MAX_LINK_HOPS: usize = 16;

#[derive(Debug, Clone)]
struct MemoryFile {
	bytes: Vec<u8>,
	modified_secs: u64,
}

/// A disk in memory, read through [`FileView`].
#[derive(Debug, Default)]
pub struct MemoryFiles {
	files: BTreeMap<String, MemoryFile>,
	folders: BTreeSet<String>,
	links: BTreeMap<String, String>,
	drives: Option<BTreeMap<char, String>>,
	hashes_made: AtomicUsize,
}

impl MemoryFiles {
	/// An empty disk.
	pub fn new() -> Self {
		Self::default()
	}

	/// Adds a file with `text` as its content and a modification time of 1000 seconds.
	pub fn with_text(self, path: &str, text: &str) -> Self {
		self.with_file(path, text.as_bytes(), 1000)
	}

	/// Adds a file with its bytes and modification time; its parent folders exist from then on.
	pub fn with_file(mut self, path: &str, bytes: &[u8], modified_secs: u64) -> Self {
		let key = key_of(path);
		self.add_parent_folders(&key);
		self.files.insert(
			key,
			MemoryFile {
				bytes: bytes.to_vec(),
				modified_secs,
			},
		);
		self
	}

	/// Adds a folder (and its parents), empty unless files are added under it.
	pub fn with_folder(mut self, path: &str) -> Self {
		let key = key_of(path);
		self.add_parent_folders(&key);
		self.folders.insert(key);
		self
	}

	/// Makes `link` another name of `target`: a file or folder reached through `link` is the one at `target`.
	pub fn with_link(mut self, link: &str, target: &str) -> Self {
		let key = key_of(link);
		self.add_parent_folders(&key);
		self.links.insert(key, key_of(target));
		self
	}

	/// Maps a drive letter (`c`, `d`, ...) to a host folder, as Wine shows it. A disk with no call of this kind cannot be asked about
	/// drives (`DriveFolder::Unknown`); once one is mapped, the drives not mapped answer `NotMapped`.
	pub fn with_drive(mut self, letter: char, host_folder: &str) -> Self {
		self.drives
			.get_or_insert_with(BTreeMap::new)
			.insert(letter.to_ascii_lowercase(), host_folder.to_string());
		self
	}

	/// How many whole-file hashes have been asked for; a test uses it to show that nothing was rehashed.
	pub fn hashes_made(&self) -> usize {
		self.hashes_made.load(Ordering::Relaxed)
	}

	fn add_parent_folders(&mut self, key: &str) {
		let mut parent = parent_key(key);
		while let Some(folder) = parent {
			self.folders.insert(folder.to_string());
			parent = parent_key(folder);
		}
	}

	/// The key with the links of its leading folders resolved; `None` when nothing exists there.
	fn resolve(&self, path: &Path) -> Option<String> {
		let mut key = key_of(&path.to_string_lossy());
		for _ in 0..MAX_LINK_HOPS {
			match self.link_prefix(&key) {
				Some((link, target)) => key = format!("{target}{}", &key[link.len()..]),
				None => return self.exists(&key).then_some(key),
			}
		}
		None
	}

	fn link_prefix(&self, key: &str) -> Option<(&String, &String)> {
		self.links.iter().find(|(link, _)| {
			key == link.as_str()
				|| key
					.strip_prefix(link.as_str())
					.is_some_and(|rest| rest.starts_with('/'))
		})
	}

	fn exists(&self, key: &str) -> bool {
		self.files.contains_key(key) || self.folders.contains(key)
	}
}

impl FileView for MemoryFiles {
	fn is_dir(&self, path: &Path) -> bool {
		self.resolve(path)
			.is_some_and(|key| self.folders.contains(&key))
	}

	fn is_file(&self, path: &Path) -> bool {
		self.resolve(path)
			.is_some_and(|key| self.files.contains_key(&key))
	}

	fn read_text(&self, path: &Path) -> Option<String> {
		let file = self.files.get(&self.resolve(path)?)?;
		String::from_utf8(file.bytes.clone()).ok()
	}

	fn stat(&self, path: &Path) -> Option<FileStat> {
		let file = self.files.get(&self.resolve(path)?)?;
		Some(FileStat {
			size_bytes: file.bytes.len() as u64,
			modified_secs: file.modified_secs,
		})
	}

	fn real_path(&self, path: &Path) -> Option<PathBuf> {
		self.resolve(path).map(PathBuf::from)
	}

	fn sha256_hex(&self, path: &Path) -> Option<String> {
		let file = self.files.get(&self.resolve(path)?)?;
		self.hashes_made.fetch_add(1, Ordering::Relaxed);
		Some(pz_core::hash::sha256_hex(&file.bytes))
	}

	fn drive_folder(&self, letter: char) -> DriveFolder {
		match &self.drives {
			None => DriveFolder::Unknown,
			Some(drives) => drives
				.get(&letter.to_ascii_lowercase())
				.map_or(DriveFolder::NotMapped, |folder| {
					DriveFolder::Folder(folder.clone())
				}),
		}
	}
}

/// The comparison key of a path: `\` read as `/`, no trailing `/`.
fn key_of(path: &str) -> String {
	let slashed = path.replace('\\', "/");
	let trimmed = slashed.trim_end_matches('/');
	if trimmed.is_empty() {
		"/".to_string()
	} else {
		trimmed.to_string()
	}
}

fn parent_key(key: &str) -> Option<&str> {
	let cut = key.rfind('/')?;
	if cut == 0 {
		return (key.len() > 1).then_some("/");
	}
	Some(&key[..cut])
}
