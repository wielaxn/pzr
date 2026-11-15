//! The items a saved chunk had lying on its squares, kept by the chunk until the item store takes them (spec world-containers.md WC25).
//!
//! The chunk's object list keeps a picture-less place for each of them (kind [`crate::objects::ObjectKind::WorldItem`]), so the list order stays the
//! file's; the record here is the file's own: the offsets, the drop time, the two flags and the item as the codec read it.

use pz_save::object::FloorItem;

use crate::view::{Level, LocalPos};

/// One saved world item object.
#[derive(Debug, Clone, PartialEq)]
pub struct SavedFloorItem {
	/// The square it lay on, in its chunk, and the level.
	pub local: LocalPos,
	pub level: Level,
	/// The place of its picture-less object in the square's list.
	pub index: usize,
	/// What the file holds of it.
	pub record: FloorItem,
}
