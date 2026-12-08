//! Finding the Steam copy of the game by reading Steam's own files: the root, the libraries, the app record and the folder it names
//! (spec PM6.2 to PM6.4). Read only; nothing starts Steam or any program, and nothing is downloaded.

use std::path::{Path, PathBuf};

use crate::app_record::{AppRecord, RecordProblem, STATE_FULLY_INSTALLED, read_record};
use crate::environment::Environment;
use crate::file_view::FileView;
use crate::libraries::{Library, LibraryListProblem, read_libraries_for};
use crate::steam_roots::{STEAMAPPS_FOLDER, existing_steam_roots};
use crate::structure::{Structure, check_structure, install_folder_in};

/// The folder of installed games inside `steamapps`.
const COMMON_FOLDER: &str = "common";

/// The game as Steam has it installed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SteamInstall {
	pub steam_root: PathBuf,
	/// The library folder that holds `steamapps`.
	pub library: PathBuf,
	pub record: AppRecord,
	/// The folder that holds the game's jar and `media` (or, when it does not, the folder the record names).
	pub folder: PathBuf,
}

/// Something the search met that the Status page can say in words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SearchProblem {
	/// No Steam folder exists at any place of this machine's list.
	NoSteamRoot,
	/// A root's list of libraries is missing or unreadable; the root alone was used.
	LibraryList {
		root: PathBuf,
		problem: LibraryListProblem,
	},
	/// A library Steam lists cannot be read (its `steamapps` folder is not there): a drive that is not mounted, or a place the program
	/// cannot see. Raised under Wine and Proton only; the search goes on.
	LibraryUnreadable { library: PathBuf },
	/// A library has a record for the game that cannot be used.
	Record {
		library: PathBuf,
		problem: RecordProblem,
	},
	/// The folder the record names is not an install.
	FolderNotAnInstall {
		folder: PathBuf,
		structure: Structure,
	},
}

/// What the search tried and found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallSearch {
	pub install: Option<SteamInstall>,
	pub steam_roots: Vec<PathBuf>,
	pub libraries_checked: Vec<PathBuf>,
	pub problems: Vec<SearchProblem>,
}

/// Finds the game of `app_id` in Steam's files: every existing root, every library of each, the record of the game in each library
/// (the one fully installed wins, else the first). The libraries that list the game are tried first; the list is a hint, never the proof.
// pzr:ext D1080 the install is found by reading Steam's files (never starting Steam) and checked against the pinned build; the stock needs no search
pub fn find_steam_install(
	view: &dyn FileView,
	environment: &Environment,
	app_id: u64,
) -> InstallSearch {
	let mut search = InstallSearch {
		install: None,
		steam_roots: existing_steam_roots(view, environment),
		libraries_checked: Vec::new(),
		problems: Vec::new(),
	};
	if search.steam_roots.is_empty() {
		search.problems.push(SearchProblem::NoSteamRoot);
		return search;
	}
	let mut found: Vec<SteamInstall> = Vec::new();
	for root in search.steam_roots.clone() {
		for library in libraries_of(view, environment, &root, app_id, &mut search) {
			if let Some(install) =
				read_install(view, &root, &library.path, app_id, &mut search.problems)
			{
				found.push(install);
			}
		}
	}
	search.install = pick_install(found);
	search
}

/// The libraries of one root not yet checked, recording the problems of its list.
fn libraries_of(
	view: &dyn FileView,
	environment: &Environment,
	root: &Path,
	app_id: u64,
	search: &mut InstallSearch,
) -> Vec<Library> {
	let list = read_libraries_for(view, environment, root, app_id);
	if let Some(problem) = list.problem {
		search.problems.push(SearchProblem::LibraryList {
			root: root.to_path_buf(),
			problem,
		});
	}
	let mut fresh = Vec::new();
	for library in list.libraries {
		let real = view
			.real_path(&library.path)
			.unwrap_or_else(|| library.path.clone());
		if search.libraries_checked.contains(&real) {
			continue;
		}
		search.libraries_checked.push(real);
		if environment.wine.is_under_wine() && !view.is_dir(&library.path.join(STEAMAPPS_FOLDER)) {
			search.problems.push(SearchProblem::LibraryUnreadable {
				library: library.path.clone(),
			});
		}
		fresh.push(library);
	}
	fresh
}

fn read_install(
	view: &dyn FileView,
	root: &Path,
	library: &Path,
	app_id: u64,
	problems: &mut Vec<SearchProblem>,
) -> Option<SteamInstall> {
	let record = match read_record(view, library, app_id)? {
		Ok(record) => record,
		Err(problem) => {
			problems.push(SearchProblem::Record {
				library: library.to_path_buf(),
				problem,
			});
			return None;
		}
	};
	let named = library
		.join(STEAMAPPS_FOLDER)
		.join(COMMON_FOLDER)
		.join(&record.install_dir);
	let folder = install_folder_in(view, &named);
	let structure = check_structure(view, &folder);
	if !structure.is_complete() {
		problems.push(SearchProblem::FolderNotAnInstall {
			folder: folder.clone(),
			structure,
		});
	}
	Some(SteamInstall {
		steam_root: root.to_path_buf(),
		library: library.to_path_buf(),
		record,
		folder,
	})
}

/// Several libraries with a record: the one whose `StateFlags` is 4, else the first.
fn pick_install(found: Vec<SteamInstall>) -> Option<SteamInstall> {
	let fully_installed = found
		.iter()
		.position(|install| install.record.state_flags == Some(STATE_FULLY_INSTALLED));
	let index = fully_installed.unwrap_or(0);
	found.into_iter().nth(index)
}
