//! Reading every script file in load order and handing each module block to the readers of the block kinds
//! (spec item-scripts.md "Files and order", grammar rule 12).

use crate::DataError;

use super::blocks::{Block, FileBlocks, read_blocks};
use super::files::{ScriptFile, ScriptSource, ordered_script_files};
use super::text::clean_script_text;

const MODULE_KIND: &str = "module";

/// Where a definition was read from.
#[derive(Debug, Clone, Copy)]
pub struct DefinitionOrigin<'a> {
	/// `pz-vanilla` or the mod id.
	pub source_id: &'a str,
	/// `media/scripts/<relative path>`.
	pub file_name: &'a str,
}

/// Something wrong in one script that the game logs and loads past.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadProblem {
	/// A block was not closed before the end of the file: nothing of the file is defined and no later file is
	/// read (rule 12).
	UnterminatedFile {
		file_name: String,
		source_id: String,
		open_header: String,
	},
	/// An item value had the wrong shape: the item and all its definitions are removed.
	ItemRemoved {
		full_type: String,
		file_name: String,
		key: String,
		value: Option<String>,
	},
	/// Another script object (recipe, fluid) failed to read and is removed.
	ScriptRemoved {
		kind: &'static str,
		full_name: String,
		file_name: String,
		reason: String,
	},
	/// The file could not be read from disk.
	UnreadableFile { file_name: String, reason: String },
}

/// What reading one file's text gave: its module blocks, or the problem that stops all reading.
pub fn modules_of_file<'t>(
	cleaned: &'t str,
	file: &ScriptFile,
) -> Result<Vec<Block<'t>>, LoadProblem> {
	match read_blocks(cleaned) {
		FileBlocks::Complete(blocks) => Ok(blocks
			.into_iter()
			.filter(|b| b.kind() == MODULE_KIND)
			.collect()),
		FileBlocks::Unterminated { open_header } => Err(LoadProblem::UnterminatedFile {
			file_name: file.reported_name(),
			source_id: file.source_id.clone(),
			open_header: open_header.to_owned(),
		}),
	}
}

/// Reads every script file of the sources in load order and calls `visit` with each module block. An unclosed
/// block stops reading for good (rule 12); problems met are returned.
pub fn read_all_script_files(
	sources: &[ScriptSource],
	mut visit: impl FnMut(&Block<'_>, DefinitionOrigin<'_>),
) -> Result<Vec<LoadProblem>, DataError> {
	let mut problems = Vec::new();
	for file in ordered_script_files(sources)? {
		let bytes = match std::fs::read(&file.path) {
			Ok(bytes) => bytes,
			Err(e) => {
				problems.push(LoadProblem::UnreadableFile {
					file_name: file.reported_name(),
					reason: e.to_string(),
				});
				continue;
			}
		};
		if let Err(problem) = visit_file_text(&file, &String::from_utf8_lossy(&bytes), &mut visit) {
			problems.push(problem);
			break;
		}
	}
	Ok(problems)
}

/// The same as [`read_all_script_files`] for files given as text, already in load order (tests and tools).
pub fn read_script_texts(
	files: &[(ScriptFile, String)],
	mut visit: impl FnMut(&Block<'_>, DefinitionOrigin<'_>),
) -> Vec<LoadProblem> {
	let mut problems = Vec::new();
	for (file, text) in files {
		if let Err(problem) = visit_file_text(file, text, &mut visit) {
			problems.push(problem);
			break;
		}
	}
	problems
}

/// Cleans one file's text and hands each of its module blocks to `visit`; the problem that stops all reading
/// when a block is never closed (rule 12).
fn visit_file_text(
	file: &ScriptFile,
	text: &str,
	visit: &mut impl FnMut(&Block<'_>, DefinitionOrigin<'_>),
) -> Result<(), LoadProblem> {
	let cleaned = clean_script_text(text);
	let file_name = file.reported_name();
	let origin = DefinitionOrigin {
		source_id: &file.source_id,
		file_name: &file_name,
	};
	for module in modules_of_file(&cleaned, file)? {
		visit(&module, origin);
	}
	Ok(())
}
