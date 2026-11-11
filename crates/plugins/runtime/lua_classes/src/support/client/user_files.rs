//! The files the Lua may read and write in the cache folder's `Lua` folder (spec/ui/options.md O15): a name with `..` is refused, a writer
//! accepts only a few extensions, missing folders are made, and a writer that is not asked to append starts the file empty.
//!
//! A client with no cache folder has an empty one: nothing exists, and what is written is dropped.

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

use super::ClientState;
use super::text_reader::TextReader;

/// The folder of the user's Lua files inside the cache folder.
const USER_LUA_FOLDER: &str = "Lua";
/// The extensions a writer accepts (O15).
const WRITABLE_EXTENSIONS: [&str; 5] = ["ini", "cfg", "txt", "log", "json"];
/// The text a name must not contain (O15).
const PARENT_PATH: &str = "..";

/// An open file the Lua writes to. A writer over no file drops what is written.
#[derive(Default)]
pub struct FileWriter {
	file: Option<File>,
}

impl FileWriter {
	/// Writes text as UTF-8.
	pub fn write(
		&mut self,
		text: &str,
	) {
		if let Some(file) = &mut self.file {
			let _ = file.write_all(text.as_bytes());
		}
	}

	/// Ends the writing.
	pub fn close(&mut self) {
		self.file = None;
	}
}

/// The path of a name in the user's Lua folder; none when there is no cache folder or the name is refused.
// pzr:dev D121 a client started with no cache folder has an empty one and drops what the Lua writes; the stock always has its folder
fn path_of(
	state: &ClientState,
	name: &str,
) -> Option<PathBuf> {
	if name.contains(PARENT_PATH) {
		return None;
	}
	Some(state.cache_dir.borrow().as_ref()?.join(USER_LUA_FOLDER).join(name))
}

/// A name with `..` is refused and the refusal is logged (O15).
fn refuses_parent_path(
	state: &ClientState,
	name: &str,
) -> bool {
	let refused = name.contains(PARENT_PATH);
	if refused {
		state.log_line("WARN : relative paths not allowed".to_owned());
	}
	refused
}

fn has_writable_extension(name: &str) -> bool {
	name.rsplit_once('.').is_some_and(|(_, extension)| WRITABLE_EXTENSIONS.contains(&extension))
}

/// A reader over the file. The file is made empty when it is missing and the Lua asked for it to be created; a name that is refused, or a
/// file that is missing and not to be created, gives none.
pub fn open_reader(
	state: &ClientState,
	name: &str,
	create_if_missing: bool,
) -> Option<TextReader> {
	if refuses_parent_path(state, name) {
		return None;
	}
	let Some(path) = path_of(state, name) else {
		return create_if_missing.then(TextReader::default);
	};
	match std::fs::read(&path) {
		Ok(bytes) => Some(TextReader::over(&bytes)),
		Err(_) if create_if_missing => {
			std::fs::create_dir_all(path.parent()?).ok()?;
			std::fs::write(&path, []).ok()?;
			Some(TextReader::default())
		}
		Err(_) => None,
	}
}

/// A writer over the file; none for a name that is refused or has an extension a writer does not accept.
pub fn open_writer(
	state: &ClientState,
	name: &str,
	create_if_missing: bool,
	append: bool,
) -> Option<FileWriter> {
	if refuses_parent_path(state, name) || !has_writable_extension(name) {
		return None;
	}
	let Some(path) = path_of(state, name) else {
		return Some(FileWriter::default());
	};
	std::fs::create_dir_all(path.parent()?).ok()?;
	let mut options = OpenOptions::new();
	options.write(true).create(create_if_missing || !append);
	if append {
		options.append(true);
	} else {
		options.truncate(true);
	}
	Some(FileWriter {
		file: options.open(path).ok(),
	})
}

/// Whether the file exists (`cacheFileExists`).
pub fn exists(
	state: &ClientState,
	name: &str,
) -> bool {
	path_of(state, name).is_some_and(|path| path.is_file())
}

#[cfg(test)]
mod tests {
	use super::*;

	fn state_over(folder: &std::path::Path) -> ClientState {
		let state = ClientState::default();
		state.cache_dir.replace(Some(folder.to_path_buf()));
		state
	}

	#[test]
	fn a_writer_makes_the_folders_and_a_reader_reads_the_file_back() {
		let folder = std::env::temp_dir().join(format!("pz-user-files-{}", std::process::id()));
		let state = state_over(&folder);
		let mut writer =
			open_writer(&state, "sub/keys.ini", true, false).expect("an ini file opens");
		writer.write("VERSION=2\r\nA=1");
		writer.close();
		let mut reader = open_reader(&state, "sub/keys.ini", false).expect("the file exists");
		assert_eq!(reader.next_line().as_deref(), Some("VERSION=2"));
		assert_eq!(reader.next_line().as_deref(), Some("A=1"));
		assert!(exists(&state, "sub/keys.ini"));
		std::fs::remove_dir_all(&folder).unwrap();
	}

	#[test]
	fn refused_names_and_missing_files_give_nothing() {
		let state = ClientState::default();
		assert!(open_writer(&state, "../keys.ini", true, false).is_none());
		assert!(open_writer(&state, "program.exe", true, false).is_none());
		assert!(open_reader(&state, "missing.ini", false).is_none());
		assert!(open_reader(&state, "missing.ini", true).is_some());
	}
}
