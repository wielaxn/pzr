//! World-level files other than chunks: the dictionary and the small files with a full layout.

mod dictionary;
mod small_files;

pub use dictionary::{
	DICTIONARY_VERSION, DictionaryEntry, ObjectNameEntry, Register, RegisterEntry, SpriteNameEntry,
	WorldDictionary,
};
pub use small_files::{
	EmptyListFile, GLOBAL_OBJECT_SYSTEM_MAGIC, GlobalModData, GlobalModDataEntry, GlobalObject,
	GlobalObjectSystem, IdKindState, IdManagerData,
};
