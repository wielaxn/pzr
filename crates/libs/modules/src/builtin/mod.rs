//! The modules the release ships as real files (spec/mods/pzr-layout.md PM1.9, PM1.10): the hash list, the start check by size and modification
//! time, `pzr repair`, and the messages when the files `ui` or `menu` are missing. Nothing is compiled into the executable.

pub mod check;
pub mod hash_list;
pub mod repair;
pub mod startup;

pub use check::{BuiltinReport, CheckCache, Integrity, assume_intact, check_builtin_files};
pub use hash_list::{HASH_LIST_PATH, HashList};
pub use repair::{RepairAction, RepairReport, RepairedFile, release_data_folder, repair};
pub use startup::{OWN_FILES_MESSAGE, StartupCheck, startup_check};
