//! The start check of the shipped modules (spec/mods/pzr-layout.md PM1.9): every file of the hash list is compared by size and modification time with
//! what the last check saw, and only a file that changed is hashed again. The result is cached in `cache/`.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;
use std::time::UNIX_EPOCH;

use pz_core::hash::sha256_hex;

use super::hash_list::{HashList, MODULES_FOLDER, namespace_of};
use crate::files::ModuleFiles;

/// The cache file inside the data folder.
pub const CHECK_CACHE_PATH: &str = "cache/release-files-check.tsv";

/// A file name part that marks a backup of a changed file kept by `pzr repair`; the check does not count it as an added file.
pub const BACKUP_MARK: &str = ".mine";

/// What the check saw of one file the last time it hashed it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Seen {
	size: u64,
	modified_ns: u128,
	sha256: String,
}

/// The cache of the check: path, size, modification time and the hash.
#[derive(Clone, Debug, Default)]
pub struct CheckCache {
	seen: HashMap<String, Seen>,
	/// True when the check changed something the cache holds.
	dirty: bool,
	hashed: usize,
}

impl CheckCache {
	/// Reads the cache of a data folder; a missing or unreadable cache is an empty one (everything is hashed).
	pub fn read(data_folder: &Path) -> CheckCache {
		let text = std::fs::read_to_string(data_folder.join(CHECK_CACHE_PATH)).unwrap_or_default();
		CheckCache {
			seen: text.lines().filter_map(parse_cache_line).collect(),
			dirty: false,
			hashed: 0,
		}
	}

	/// Writes the cache back when the check changed it. A cache that cannot be written is not an error: the next check hashes again.
	pub fn write(&self, data_folder: &Path) {
		if !self.dirty {
			return;
		}
		let path = data_folder.join(CHECK_CACHE_PATH);
		let mut lines: Vec<String> = self
			.seen
			.iter()
			.map(|(file, s)| format!("{}\t{}\t{}\t{file}", s.size, s.modified_ns, s.sha256))
			.collect();
		lines.sort();
		let write = || -> std::io::Result<()> {
			std::fs::create_dir_all(path.parent().unwrap_or(Path::new(".")))?;
			std::fs::write(&path, lines.join("\n") + "\n")
		};
		let _ = write();
	}

	/// How many files were hashed since the cache was read.
	pub fn hashed_this_run(&self) -> usize {
		self.hashed
	}

	/// The hash of a file: from the cache when its size and modification time are those of the last check, else computed.
	fn hash_of(&mut self, relative: &str, path: &Path) -> Option<String> {
		let meta = std::fs::metadata(path).ok()?;
		let size = meta.len();
		let modified_ns = meta
			.modified()
			.ok()
			.and_then(|time| time.duration_since(UNIX_EPOCH).ok())
			.map_or(0, |d| d.as_nanos());
		if let Some(seen) = self.seen.get(relative)
			&& seen.size == size
			&& seen.modified_ns == modified_ns
		{
			return Some(seen.sha256.clone());
		}
		let sha256 = sha256_hex(&std::fs::read(path).ok()?);
		self.hashed += 1;
		self.dirty = true;
		self.seen.insert(
			relative.to_owned(),
			Seen {
				size,
				modified_ns,
				sha256: sha256.clone(),
			},
		);
		Some(sha256)
	}
}

fn parse_cache_line(line: &str) -> Option<(String, Seen)> {
	let mut parts = line.splitn(4, '\t');
	let size = parts.next()?.parse().ok()?;
	let modified_ns = parts.next()?.parse().ok()?;
	let sha256 = parts.next()?.to_owned();
	let path = parts.next()?.to_owned();
	Some((
		path,
		Seen {
			size,
			modified_ns,
			sha256,
		},
	))
}

/// What the check found in one shipped module.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Integrity {
	/// Listed files that are not there.
	pub missing: Vec<String>,
	/// Listed files whose content is not the release's.
	pub changed: Vec<String>,
	/// Files in the module's folder that the list does not name.
	pub added: Vec<String>,
}

impl Integrity {
	/// Every file is there and equal to the release's.
	pub fn is_intact(&self) -> bool {
		self.missing.is_empty() && self.changed.is_empty() && self.added.is_empty()
	}
}

/// The result of a check of every module the list names.
#[derive(Clone, Debug, Default)]
pub struct BuiltinReport {
	pub modules: BTreeMap<String, Integrity>,
}

impl BuiltinReport {
	/// The modules whose files all match the list: the built-in modules.
	pub fn builtin(&self) -> HashSet<String> {
		self.of_state(|integrity| integrity.is_intact())
	}

	/// The modules that lost a file: they are refused.
	pub fn damaged(&self) -> HashMap<String, Vec<String>> {
		self.modules
			.iter()
			.filter(|(_, integrity)| !integrity.missing.is_empty())
			.map(|(namespace, integrity)| (namespace.clone(), integrity.missing.clone()))
			.collect()
	}

	/// The modules with a changed or added file and none missing: they stay modules of their namespace, without the built-in standing.
	pub fn changed_since_release(&self) -> HashSet<String> {
		self.of_state(|i| i.missing.is_empty() && !i.is_intact())
	}

	fn of_state(&self, wanted: impl Fn(&Integrity) -> bool) -> HashSet<String> {
		self.modules
			.iter()
			.filter(|(_, integrity)| wanted(integrity))
			.map(|(namespace, _)| namespace.clone())
			.collect()
	}

	/// One line for each problem, for the log and the verify command.
	pub fn problems(&self) -> Vec<String> {
		let mut lines = Vec::new();
		for (namespace, integrity) in &self.modules {
			for file in &integrity.missing {
				lines.push(format!("{namespace}: missing {file}"));
			}
			for file in &integrity.changed {
				lines.push(format!("{namespace}: changed since release: {file}"));
			}
			for file in &integrity.added {
				lines.push(format!("{namespace}: not in the release: {file}"));
			}
		}
		lines
	}
}

/// Checks every module the list names against the files of the data folder.
// pzr:ext D1382 the release's own module files are checked against a hash list by size and time, hashing only a changed file
pub fn check_builtin_files(
	data_folder: &Path,
	list: &HashList,
	cache: &mut CheckCache,
) -> BuiltinReport {
	let mut report = BuiltinReport::default();
	for namespace in list.namespaces() {
		let mut integrity = Integrity::default();
		for (relative, expected) in list.files_of(&namespace) {
			match cache.hash_of(relative, &data_folder.join(relative)) {
				None => integrity.missing.push(relative.clone()),
				Some(found) if found != *expected => integrity.changed.push(relative.clone()),
				Some(_) => {}
			}
		}
		integrity.added = added_files(data_folder, list, &namespace);
		report.modules.insert(namespace, integrity);
	}
	report
}

/// A development run (a debug build, `--dev-mode`) skips the check: every module of the list counts as intact.
pub fn assume_intact(list: &HashList) -> BuiltinReport {
	BuiltinReport {
		modules: list
			.namespaces()
			.into_iter()
			.map(|namespace| (namespace, Integrity::default()))
			.collect(),
	}
}

fn added_files(data_folder: &Path, list: &HashList, namespace: &str) -> Vec<String> {
	let folder = data_folder.join(MODULES_FOLDER).join(namespace);
	ModuleFiles::scan(&folder)
		.paths()
		.iter()
		.map(|file| format!("{MODULES_FOLDER}/{namespace}/{file}"))
		.filter(|relative| !relative.contains(BACKUP_MARK))
		.filter(|relative| !list.files().contains_key(relative))
		.filter(|relative| namespace_of(relative) == Some(namespace))
		.collect()
}
