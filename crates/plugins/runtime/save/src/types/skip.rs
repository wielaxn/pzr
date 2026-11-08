use std::fmt;

use pz_world::view::{ChunkPos, SquarePos};

// pzr:dev D019 a save leaves a chunk as it was, still dirty and listed with a reason, when its file is missing, unreadable or lists other objects
/// Why a dirty chunk was not written. The chunk stays dirty and its file stays as it was.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SkipReason {
	/// The save has no file for the chunk: the world made it from the map, and a record to start from does not exist yet.
	NoFile,
	/// The file could not be read or decoded.
	Unreadable(String),
	/// A square has another number of saved objects than the world's list: an object was added or removed, and the saved class of
	/// an added object is not known to the world.
	ObjectsDiffer {
		square: SquarePos,
		saved: usize,
		world: usize,
	},
	/// A saved object has another number of attached sprites than the world's.
	AttachedSpritesDiffer {
		square: SquarePos,
	},
	/// The world has a square the file lacks, or the file has one the world lacks.
	SquaresDiffer,
	/// The new file could not be encoded or written.
	NotWritten(String),
}

impl fmt::Display for SkipReason {
	fn fmt(
		&self,
		f: &mut fmt::Formatter<'_>,
	) -> fmt::Result {
		match self {
			SkipReason::NoFile => write!(f, "the save has no file for the chunk"),
			SkipReason::Unreadable(why) => write!(f, "the file cannot be read: {why}"),
			SkipReason::ObjectsDiffer {
				square,
				saved,
				world,
			} => write!(
				f,
				"square {},{},{} has {saved} saved objects and {world} in the world",
				square.x, square.y, square.z
			),
			SkipReason::AttachedSpritesDiffer {
				square,
			} => write!(
				f,
				"an object of square {},{},{} has another number of attached sprites",
				square.x, square.y, square.z
			),
			SkipReason::SquaresDiffer => write!(f, "the world and the file have different squares"),
			SkipReason::NotWritten(why) => write!(f, "the file was not written: {why}"),
		}
	}
}

/// A dirty chunk that was left out of a save, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkippedChunk {
	pub pos: ChunkPos,
	pub reason: SkipReason,
}
