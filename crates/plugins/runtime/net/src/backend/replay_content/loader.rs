//! Reads the directory `tools/protocol/replay_content.py` writes: `content.bin` and `manifest.tsv`.
//!
//! Each manifest line is `kind TAB a TAB b TAB offset TAB length`: one body in `content.bin`. See the tool's header
//! for the kinds.

use std::fmt;
use std::path::{Path, PathBuf};

use crate::backend::replay_content::ReplayContent;
use crate::types::content::ContentPacket;

const MANIFEST_FILE: &str = "manifest.tsv";
const BLOB_FILE: &str = "content.bin";
const FIELDS_PER_LINE: usize = 5;

/// Why the replay content could not be read.
#[derive(Debug)]
pub enum ReplayError {
	/// A file is missing or unreadable. The content is class B data that lives only under `.local/`.
	Io {
		/// The file.
		path: PathBuf,
		/// The system's message.
		message: String,
	},
	/// A manifest line is malformed or points outside the blob.
	Manifest {
		/// 1-based line number.
		line: usize,
		/// What is wrong.
		problem: &'static str,
	},
}

impl fmt::Display for ReplayError {
	fn fmt(
		&self,
		f: &mut fmt::Formatter<'_>,
	) -> fmt::Result {
		match self {
			Self::Io {
				path,
				message,
			} => write!(f, "{}: {message}", path.display()),
			Self::Manifest {
				line,
				problem,
			} => write!(f, "{MANIFEST_FILE} line {line}: {problem}"),
		}
	}
}

impl std::error::Error for ReplayError {}

/// How many folders up from this crate (`crates1/plugins/runtime/net`) the repository root is.
const CRATE_DEPTH_BELOW_ROOT: usize = 4;

/// Where the prepared content lives in the repository (`.local/golden/net_replay`).
pub fn default_directory() -> PathBuf {
	let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
	let root = manifest_dir.ancestors().nth(CRATE_DEPTH_BELOW_ROOT).unwrap_or(manifest_dir);
	root.join(".local/golden/net_replay")
}

impl ReplayContent {
	/// Reads the prepared content from a directory.
	pub fn load(directory: &Path) -> Result<Self, ReplayError> {
		let manifest = read(&directory.join(MANIFEST_FILE))?;
		let blob = read(&directory.join(BLOB_FILE))?;
		let manifest = String::from_utf8_lossy(&manifest);
		let mut content = Self::default();
		for (index, line) in manifest.lines().enumerate().filter(|(_, l)| !l.is_empty()) {
			let row = Row::parse(line, &blob).map_err(|problem| ReplayError::Manifest {
				line: index + 1,
				problem,
			})?;
			content.add(row);
		}
		content.choose_stand_in();
		Ok(content)
	}

	fn add(
		&mut self,
		row: Row,
	) {
		let body = row.body.to_vec();
		match row.kind {
			"region" => self.regions.push(body),
			"data_set" => {
				self.data_sets.insert(row.a as u8, body);
			}
			"reply" => self.add_reply(row.name, body),
			"iso_region" => self.region_updates.push(body),
			"entry" => self.entry.push(ContentPacket {
				type_id: row.b as u16,
				body,
			}),
			"periodic" => {
				self.periodic.insert(row.b as u16, body);
			}
			"chunk" => {
				self.chunks.insert((row.a as i32, row.b as i32), body);
			}
			"chunk_state" => {
				self.chunk_states.entry((row.a as i16, row.b as i16)).or_default().push(body)
			}
			_ => {}
		}
	}

	fn add_reply(
		&mut self,
		name: &str,
		body: Vec<u8>,
	) {
		match name {
			"radio_data" => self.radio_data = Some(body),
			"fishing_data" => self.fishing_data = Some(body),
			"create_player" => self.new_player = Some(body),
			_ => {}
		}
	}
}

struct Row<'a> {
	kind: &'a str,
	/// The first number column, or 0 when the column is a name.
	a: i64,
	/// The text of the first column (for `reply` rows, the reply's name).
	name: &'a str,
	b: i64,
	body: &'a [u8],
}

impl<'a> Row<'a> {
	fn parse(
		line: &'a str,
		blob: &'a [u8],
	) -> Result<Self, &'static str> {
		let fields: Vec<&str> = line.split('\t').collect();
		if fields.len() != FIELDS_PER_LINE {
			return Err("expected five tab-separated fields");
		}
		let number = |text: &str| text.parse::<i64>().map_err(|_| "a number is expected");
		let offset: usize = fields[3].parse().map_err(|_| "bad offset")?;
		let length: usize = fields[4].parse().map_err(|_| "bad length")?;
		let body = blob
			.get(offset..offset.checked_add(length).ok_or("bad length")?)
			.ok_or("a body lies outside content.bin")?;
		Ok(Self {
			kind: fields[0],
			a: number(fields[1]).unwrap_or(0),
			name: fields[1],
			b: number(fields[2])?,
			body,
		})
	}
}

fn read(path: &Path) -> Result<Vec<u8>, ReplayError> {
	std::fs::read(path).map_err(|error| ReplayError::Io {
		path: path.to_owned(),
		message: error.to_string(),
	})
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_manifest_line_selects_a_slice_of_the_blob() {
		let row = Row::parse("chunk\t5\t-3\t2\t3", &[0, 1, 2, 3, 4, 5]).unwrap();
		assert_eq!((row.kind, row.a, row.b, row.body), ("chunk", 5, -3, &[2u8, 3, 4][..]));
	}

	#[test]
	fn a_line_that_points_outside_the_blob_is_rejected() {
		assert!(Row::parse("chunk\t1\t1\t4\t10", &[0; 8]).is_err());
	}

	#[test]
	fn a_missing_directory_is_a_readable_error() {
		let error = ReplayContent::load(Path::new("/nonexistent/net_replay")).unwrap_err();
		assert!(error.to_string().contains("manifest.tsv"));
	}
}
