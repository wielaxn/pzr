//! One object of a square as readers and builders hand it around: the picture shown, the kind, the sprites attached and a few
//! flags. The chunk stores it packed (see `element.rs`); this is the owned form for building a chunk and for tests.

use crate::objects::ObjectKind;

use crate::view::SpriteId;

/// Facts about one object that are not in its picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ObjectFlags(u8);

impl ObjectFlags {
	pub const NONE: ObjectFlags = ObjectFlags(0);
	/// map-files O6: the object is in the square's special list (doors, windows, curtains placed at the end).
	pub const SPECIAL: ObjectFlags = ObjectFlags(1 << 0);
	/// erosion made the object (grass, plants, bushes, trees); the map files did not.
	pub const FROM_EROSION: ObjectFlags = ObjectFlags(1 << 1);

	/// The flags as the chunk stores them (two bits).
	pub(crate) fn bits(self) -> u8 {
		self.0
	}

	pub(crate) fn from_bits(bits: u8) -> ObjectFlags {
		ObjectFlags(bits)
	}

	pub fn has(
		self,
		other: ObjectFlags,
	) -> bool {
		self.0 & other.0 == other.0
	}

	pub fn with(
		self,
		other: ObjectFlags,
	) -> ObjectFlags {
		ObjectFlags(self.0 | other.0)
	}

	pub(crate) fn special_if(special: bool) -> ObjectFlags {
		if special {
			ObjectFlags::SPECIAL
		} else {
			ObjectFlags::NONE
		}
	}
}

/// One object of a square.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectData {
	pub sprite: SpriteId,
	pub kind: ObjectKind,
	pub flags: ObjectFlags,
	pub attached: Box<[SpriteId]>,
}
