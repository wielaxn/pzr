//! World-level files other than chunks: the dictionary and the small files with a full layout.

mod dictionary;
mod small_files;
mod solo_files;

pub use dictionary::{
	DICTIONARY_VERSION, DictionaryEntry, ObjectNameEntry, Register, RegisterEntry, SpriteNameEntry,
	WorldDictionary,
};
pub use small_files::{
	EmptyListFile, GLOBAL_OBJECT_SYSTEM_MAGIC, GlobalModData, GlobalModDataEntry, GlobalObject,
	GlobalObjectSystem, IdKindState, IdManagerData,
};
pub use solo_files::{
	ClockRecord, DEFAULT_CELL_OFFSETS, EMPTY_SOLO_FILES, EMPTY_STATISTICS, MapVersionFile, SAVE_VERSION, WorldGenerationFile,
};
