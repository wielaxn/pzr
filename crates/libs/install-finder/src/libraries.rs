//! The Steam libraries: the folders that hold `steamapps`, listed in `steamapps/libraryfolders.vdf` (spec PM6.3). The root itself is
//! always one. Two layouts of the file are read: entries that are tables with a `path` (the newer file) and entries that are plain
//! path text (the older file).

use std::path::{Path, PathBuf};

use crate::file_view::FileView;
use crate::steam_roots::{STEAMAPPS_FOLDER, windows_path};
use crate::vdf::{VdfEntry, VdfValue, parse_vdf, table_of, text_of};

const LIBRARY_LIST_FILE: &str = "libraryfolders.vdf";
const LIBRARY_LIST_KEY: &str = "libraryfolders";
const LIBRARY_PATH_KEY: &str = "path";
const LIBRARY_APPS_KEY: &str = "apps";

/// One library folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Library {
	pub path: PathBuf,
	/// Whether the file's `apps` table lists the app id asked for. A hint to try this library first, never the proof.
	pub lists_app: bool,
}

/// Why the list of libraries could not be read in full.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LibraryListProblem {
	/// There is no `libraryfolders.vdf` under the root.
	Missing,
	/// The file is not in Valve's text format.
	Unreadable,
}

/// The libraries of one Steam root, root first, and why the list is short when it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LibraryList {
	pub libraries: Vec<Library>,
	pub problem: Option<LibraryListProblem>,
}

/// Reads the libraries of `root`. The root is the first library even when the file does not list it; a file that is missing or
/// unreadable leaves the root alone and says why.
pub fn read_libraries(view: &dyn FileView, root: &Path, app_id: u64) -> LibraryList {
	let mut list = LibraryList {
		libraries: vec![Library {
			path: root.to_path_buf(),
			lists_app: false,
		}],
		problem: None,
	};
	let file = root.join(STEAMAPPS_FOLDER).join(LIBRARY_LIST_FILE);
	let Some(text) = view.read_text(&file) else {
		list.problem = Some(LibraryListProblem::Missing);
		return list;
	};
	let Ok(entries) = parse_vdf(&text) else {
		list.problem = Some(LibraryListProblem::Unreadable);
		return list;
	};
	let listed = table_of(&entries, LIBRARY_LIST_KEY).unwrap_or(&[]);
	for library in listed.iter().filter_map(|entry| library_of(entry, app_id)) {
		add_library(view, &mut list.libraries, library);
	}
	list.libraries.sort_by_key(|library| !library.lists_app);
	list
}

/// A numbered entry as a library; the file's other keys (statistics counters and the like) are not libraries.
fn library_of(entry: &VdfEntry, app_id: u64) -> Option<Library> {
	if entry.key.is_empty() || !entry.key.chars().all(|c| c.is_ascii_digit()) {
		return None;
	}
	match &entry.value {
		VdfValue::Text(path) => Some(Library {
			path: library_path(path),
			lists_app: false,
		}),
		VdfValue::Table(table) => Some(Library {
			path: library_path(text_of(table, LIBRARY_PATH_KEY)?),
			lists_app: table_of(table, LIBRARY_APPS_KEY)
				.is_some_and(|apps| apps.iter().any(|app| app.key == app_id.to_string())),
		}),
	}
}

/// A path as the file writes it: a Windows drive path keeps its backslashes (the reader already undid the doubling).
fn library_path(text: &str) -> PathBuf {
	if looks_like_windows_path(text) {
		windows_path(text)
	} else {
		PathBuf::from(text)
	}
}

fn looks_like_windows_path(text: &str) -> bool {
	let bytes = text.as_bytes();
	bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
}

/// Adds the library unless the same real folder is already listed (a link and its target count once; the entry for the root
/// is that one); the hint carries over to the folder already listed.
fn add_library(view: &dyn FileView, libraries: &mut Vec<Library>, library: Library) {
	let real = real_or_given(view, &library.path);
	let known = libraries
		.iter_mut()
		.find(|known| real_or_given(view, &known.path) == real);
	match known {
		Some(known) => known.lists_app |= library.lists_app,
		None => libraries.push(library),
	}
}

fn real_or_given(view: &dyn FileView, path: &Path) -> PathBuf {
	view.real_path(path).unwrap_or_else(|| path.to_path_buf())
}
