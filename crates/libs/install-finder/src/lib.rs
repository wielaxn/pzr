//! Finds the player's own Steam copy of Project Zomboid by reading Steam's files, checks it against the pinned build, and keeps the
//! checks cheap at every later start (spec `mods/pzr-layout.md`, section 6, ledger `mods.pzr.install.001`).
//!
//! Read only, and nothing leaves the machine: this crate never starts Steam or any program, never uses a Steam address, never
//! writes a file and never downloads anything. Every question about the disk goes through [`FileView`], so a fixture tree stands in
//! for a machine; the machine itself is an [`Environment`] value.
//!
//! - [`steam_root_candidates`], [`existing_steam_roots`]: where Steam lives, per operating system (PM6.2).
//! - [`read_libraries`]: the libraries of a root from `libraryfolders.vdf`, both layouts (PM6.3).
//! - [`AppRecord`]: the app record of the game (PM6.4).
//! - [`find_steam_install`]: the three above, and the folder the record names.
//! - [`verify_steam_folder`], [`verify_manual_folder`]: the checks against the pin and the support table (PM6.5).
//! - [`restart_check`]: the cheap check of every start after the first (PM6.6).
//! - [`working_folder_install`]: the install folder when the program starts inside one.
//! - Under Wine and Proton (PM6.11 to PM6.26): [`WineCase`] in the [`Environment`], the host user read from the host's own files
//!   ([`read_host_user`]), the host's Steam folders through `Z:`, and [`convert_text`], the rule that turns a typed folder text into
//!   its Windows and host spellings.

pub mod app_record;
pub mod environment;
pub mod file_view;
pub mod host_user;
pub mod libraries;
pub mod memory_files;
pub mod path_spelling;
pub mod path_text;
pub mod pin;
#[cfg(windows)]
mod registry;
pub mod report;
pub mod restart_check;
pub mod search;
pub mod steam_roots;
pub mod structure;
pub mod support;
pub mod vdf;
pub mod verdict;
pub mod verify;
pub mod wine_case;
pub mod wine_detect;
#[cfg(windows)]
mod wine_host;

pub use app_record::{
	AppRecord, RecordProblem, STATE_FULLY_INSTALLED, UpdateState, read_record, record_file_name,
};
pub use environment::{Environment, Os, RegistryValues};
pub use file_view::{DiskFiles, DriveFolder, FileStat, FileView};
pub use host_user::{HostUser, HostUserFailure, read_host_user};
pub use libraries::{Library, LibraryList, LibraryListProblem, read_libraries, read_libraries_for};
pub use memory_files::MemoryFiles;
pub use path_spelling::{PathRefusal, linux_to_windows};
pub use path_text::{PathAnswer, Spelling, TypedPath, convert_text};
pub use pin::{PINNED, Pin};
pub use restart_check::{Change, RestartCheck, StoredRecord, restart_check};
pub use search::{InstallSearch, SearchProblem, SteamInstall, find_steam_install};
pub use steam_roots::{existing_steam_roots, steam_root_candidates};
pub use structure::{
	INSTALL_JAR, INSTALL_MEDIA, Structure, check_structure, install_folder_in,
	working_folder_install,
};
pub use support::{SupportClass, SupportRow, SupportTable};
pub use verdict::{JarFacts, Note, UNKNOWN_VERSION, Verdict, Verification};
pub use verify::{KnownJar, VerifyContext, verify_manual_folder, verify_steam_folder};
pub use wine_case::{ProtonVariables, WineCase, WineHost};
pub use wine_detect::detect_wine_case;
