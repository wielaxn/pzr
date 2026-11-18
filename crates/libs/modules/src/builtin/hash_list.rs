//! The hash list of the release's own modules, `settings/release-files.sha256` (spec/mods/pzr-layout.md PM1.9): one line per shipped file, the
//! SHA-256 and the path relative to the data folder, in the format of the `sha256sum` tool (`<hash>  <path>`).

use std::collections::BTreeMap;
use std::path::Path;

use pz_core::hash::sha256_hex;

/// Where the list sits in the data folder.
pub const HASH_LIST_PATH: &str = "settings/release-files.sha256";

/// The folder of the data folder that holds the modules; every listed path starts with it.
pub const MODULES_FOLDER: &str = "modules";

/// The files of the release's modules and their hashes, by path relative to the data folder (`/` separated).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HashList {
	files: BTreeMap<String, String>,
}

impl HashList {
	pub fn new() -> HashList {
		HashList::default()
	}

	/// Adds a file; a path is listed once.
	pub fn insert(&mut self, path: impl Into<String>, sha256: impl Into<String>) {
		self.files.insert(path.into(), sha256.into());
	}

	/// The listed files, by path.
	pub fn files(&self) -> &BTreeMap<String, String> {
		&self.files
	}

	pub fn is_empty(&self) -> bool {
		self.files.is_empty()
	}

	/// The namespaces of the modules the list names, in order.
	pub fn namespaces(&self) -> Vec<String> {
		let mut names: Vec<String> = self
			.files
			.keys()
			.filter_map(|path| namespace_of(path))
			.map(str::to_owned)
			.collect();
		names.dedup();
		names
	}

	/// The listed files of one module.
	pub fn files_of<'a>(
		&'a self,
		namespace: &'a str,
	) -> impl Iterator<Item = (&'a String, &'a String)> + 'a {
		self.files
			.iter()
			.filter(move |(path, _)| namespace_of(path) == Some(namespace))
	}

	/// Reads the text of a list. A line that is not `<64 hex digits>  <path>` is an error naming its number.
	pub fn parse(text: &str) -> Result<HashList, String> {
		let mut list = HashList::new();
		for (at, line) in text.lines().enumerate() {
			if line.trim().is_empty() {
				continue;
			}
			let (hash, path) = line
				.split_once("  ")
				.filter(|(hash, path)| is_sha256_hex(hash) && !path.is_empty())
				.ok_or_else(|| format!("line {}: not `<sha256>  <path>`", at + 1))?;
			list.insert(path, hash);
		}
		Ok(list)
	}

	/// The text of the list, sorted by path.
	pub fn to_text(&self) -> String {
		self.files
			.iter()
			.map(|(path, hash)| format!("{hash}  {path}\n"))
			.collect()
	}

	/// Reads the list of a data folder.
	pub fn read(data_folder: &Path) -> Result<HashList, String> {
		let path = data_folder.join(HASH_LIST_PATH);
		let text =
			std::fs::read_to_string(&path).map_err(|why| format!("{}: {why}", path.display()))?;
		HashList::parse(&text).map_err(|why| format!("{}: {why}", path.display()))
	}

	/// Makes the list of the module folders `folders` (each a folder named by its namespace, as it will sit in `modules/`): every file below them.
	pub fn of_module_folders(folders: &[&Path]) -> Result<HashList, String> {
		let mut list = HashList::new();
		for folder in folders {
			let namespace = folder
				.file_name()
				.and_then(|n| n.to_str())
				.ok_or_else(|| format!("{}: no folder name", folder.display()))?;
			for file in crate::files::ModuleFiles::scan(folder).paths() {
				let bytes = std::fs::read(folder.join(file))
					.map_err(|why| format!("{}/{file}: {why}", folder.display()))?;
				list.insert(
					format!("{MODULES_FOLDER}/{namespace}/{file}"),
					sha256_hex(&bytes),
				);
			}
		}
		Ok(list)
	}
}

fn is_sha256_hex(text: &str) -> bool {
	text.len() == 64
		&& text
			.bytes()
			.all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// The namespace of a listed path (`modules/<namespace>/...`).
pub fn namespace_of(path: &str) -> Option<&str> {
	let mut parts = path.split('/');
	(parts.next() == Some(MODULES_FOLDER)).then_some(())?;
	parts.next().filter(|namespace| !namespace.is_empty())
}
