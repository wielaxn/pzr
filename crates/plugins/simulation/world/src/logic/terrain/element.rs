//! One object of a square as the chunk arena stores it: 12 bytes (`docs/design/world.md` section 3.2).
//!
//! ```text
//! sprite  u32   the picture shown (a tile catalog id)
//! flags   u16   bit 0 special list, bit 1 made by erosion, bit 2 has attached sprites, bit 3 has an entity, bits 5 to 9 the object kind
//! state   [u8;6] with attached sprites: start (u32) and length (u16) of the run in the chunk's attached table;
//!                with an entity: the place (u32) of its record in the chunk's promoted table; else zero
//! ```
//!
//! Bit 4 (the object is in the default state of its kind) stays free. Nothing here changes the order of objects: the list order
//! is behaviour.

use crate::objects::ObjectKind;

use super::objects::{ObjectData, ObjectFlags};
use crate::view::SpriteId;

const HAS_ATTACHED: u16 = 1 << 2;
const HAS_ENTITY: u16 = 1 << 3;
const KIND_SHIFT: u16 = 5;
const KIND_MASK: u16 = 0b1_1111;
/// The bits of the flag word that are the public [`ObjectFlags`].
const OBJECT_FLAG_BITS: u16 = 0b11;
const STATE_BYTES: usize = 6;

/// Where a run of attached sprites sits in the chunk's attached table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttachedRun {
	pub start: u32,
	pub len: u16,
}

/// One object of a square, packed into 12 bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Element {
	sprite: u32,
	flags: u16,
	state: [u8; STATE_BYTES],
}

const _: () = assert!(std::mem::size_of::<Element>() == 12);

impl Element {
	/// An unused slot.
	pub const EMPTY: Element = Element {
		sprite: 0,
		flags: 0,
		state: [0; STATE_BYTES],
	};

	/// Packs an object. `attached` says where its attached sprites were put, when it has any.
	pub fn of_object(
		object: &ObjectData,
		attached: Option<AttachedRun>,
	) -> Element {
		let flags = u16::from(object.flags.bits()) | kind_code(object.kind) << KIND_SHIFT;
		Element {
			sprite: object.sprite.0,
			flags,
			state: [0; STATE_BYTES],
		}
		.with_attached(attached)
	}

	pub fn sprite(self) -> SpriteId {
		SpriteId(self.sprite)
	}

	pub fn with_sprite(
		self,
		sprite: SpriteId,
	) -> Element {
		Element {
			sprite: sprite.0,
			..self
		}
	}

	pub fn kind(self) -> ObjectKind {
		kind_of_code((self.flags >> KIND_SHIFT) & KIND_MASK)
	}

	pub fn flags(self) -> ObjectFlags {
		ObjectFlags::from_bits((self.flags & OBJECT_FLAG_BITS) as u8)
	}

	/// The run of attached sprites, `None` when the object has none.
	pub fn attached_run(self) -> Option<AttachedRun> {
		if self.flags & HAS_ATTACHED == 0 {
			return None;
		}
		let [a, b, c, d, e, f] = self.state;
		Some(AttachedRun {
			start: u32::from_le_bytes([a, b, c, d]),
			len: u16::from_le_bytes([e, f]),
		})
	}

	/// The place of the object's record in the chunk's promoted table, `None` when the object has no entity.
	pub fn entity_place(self) -> Option<u32> {
		if self.flags & HAS_ENTITY == 0 {
			return None;
		}
		let [a, b, c, d, _, _] = self.state;
		Some(u32::from_le_bytes([a, b, c, d]))
	}

	/// The same object tied to the promoted record at `place`. The record holds the object's attached sprites from now on.
	pub fn with_entity(
		self,
		place: u32,
	) -> Element {
		let mut state = [0; STATE_BYTES];
		state[..4].copy_from_slice(&place.to_le_bytes());
		Element {
			flags: (self.flags & !HAS_ATTACHED) | HAS_ENTITY,
			state,
			..self
		}
	}

	/// The same object with another run of attached sprites (or none).
	pub fn with_attached(
		self,
		attached: Option<AttachedRun>,
	) -> Element {
		let Some(run) = attached else {
			return Element {
				flags: self.flags & !HAS_ATTACHED,
				state: [0; STATE_BYTES],
				..self
			};
		};
		let mut state = [0; STATE_BYTES];
		state[..4].copy_from_slice(&run.start.to_le_bytes());
		state[4..].copy_from_slice(&run.len.to_le_bytes());
		Element {
			flags: self.flags | HAS_ATTACHED,
			state,
			..self
		}
	}
}

fn kind_code(kind: ObjectKind) -> u16 {
	match kind {
		ObjectKind::Door => 0,
		ObjectKind::LightSwitch => 1,
		ObjectKind::Curtain => 2,
		ObjectKind::Window => 3,
		ObjectKind::WindowFrame => 4,
		ObjectKind::Barbecue => 5,
		ObjectKind::Fireplace => 6,
		ObjectKind::CombinationWasherDryer => 7,
		ObjectKind::ClothingDryer => 8,
		ObjectKind::ClothingWasher => 9,
		ObjectKind::Stove => 10,
		ObjectKind::Jukebox => 11,
		ObjectKind::Radio => 12,
		ObjectKind::Television => 13,
		ObjectKind::Mannequin => 14,
		ObjectKind::Tree => 15,
		ObjectKind::WorldItem => 17,
		ObjectKind::Plain => 16,
	}
}

/// The kind a code stands for. A code no kind has reads as a plain object: only `kind_code` writes them.
fn kind_of_code(code: u16) -> ObjectKind {
	match code {
		0 => ObjectKind::Door,
		1 => ObjectKind::LightSwitch,
		2 => ObjectKind::Curtain,
		3 => ObjectKind::Window,
		4 => ObjectKind::WindowFrame,
		5 => ObjectKind::Barbecue,
		6 => ObjectKind::Fireplace,
		7 => ObjectKind::CombinationWasherDryer,
		8 => ObjectKind::ClothingDryer,
		9 => ObjectKind::ClothingWasher,
		10 => ObjectKind::Stove,
		11 => ObjectKind::Jukebox,
		12 => ObjectKind::Radio,
		13 => ObjectKind::Television,
		14 => ObjectKind::Mannequin,
		15 => ObjectKind::Tree,
		17 => ObjectKind::WorldItem,
		_ => ObjectKind::Plain,
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const EVERY_KIND: [ObjectKind; 18] = [
		ObjectKind::Door,
		ObjectKind::LightSwitch,
		ObjectKind::Curtain,
		ObjectKind::Window,
		ObjectKind::WindowFrame,
		ObjectKind::Barbecue,
		ObjectKind::Fireplace,
		ObjectKind::CombinationWasherDryer,
		ObjectKind::ClothingDryer,
		ObjectKind::ClothingWasher,
		ObjectKind::Stove,
		ObjectKind::Jukebox,
		ObjectKind::Radio,
		ObjectKind::Television,
		ObjectKind::Mannequin,
		ObjectKind::Tree,
		ObjectKind::WorldItem,
		ObjectKind::Plain,
	];

	fn object(
		kind: ObjectKind,
		flags: ObjectFlags,
	) -> ObjectData {
		ObjectData {
			sprite: SpriteId(0x00AB_CDEF),
			kind,
			flags,
			attached: Box::default(),
		}
	}

	#[test]
	fn every_kind_and_flag_comes_back_out_of_the_twelve_bytes() {
		let flags = ObjectFlags::SPECIAL.with(ObjectFlags::FROM_EROSION);
		for kind in EVERY_KIND {
			for flags in [ObjectFlags::NONE, ObjectFlags::SPECIAL, flags] {
				let element = Element::of_object(&object(kind, flags), None);
				assert_eq!(
					(element.kind(), element.flags(), element.sprite()),
					(kind, flags, SpriteId(0x00AB_CDEF))
				);
				assert_eq!(element.attached_run(), None);
			}
		}
	}

	#[test]
	fn an_attached_run_is_kept_in_the_state_bytes_and_replaced_without_touching_the_rest() {
		let run = AttachedRun {
			start: 70_000,
			len: 3,
		};
		let element =
			Element::of_object(&object(ObjectKind::Window, ObjectFlags::SPECIAL), Some(run));
		assert_eq!(element.attached_run(), Some(run));
		assert_eq!(element.kind(), ObjectKind::Window);
		let other = AttachedRun {
			start: 5,
			len: 1,
		};
		let moved = element.with_attached(Some(other));
		assert_eq!(moved.attached_run(), Some(other));
		assert_eq!((moved.kind(), moved.flags()), (element.kind(), element.flags()));
		assert_eq!(element.with_attached(None).attached_run(), None);
	}

	#[test]
	fn an_entity_place_replaces_the_attached_run_and_leaves_the_sprite_kind_and_flags() {
		let attached = AttachedRun {
			start: 9,
			len: 2,
		};
		let packed =
			Element::of_object(&object(ObjectKind::Door, ObjectFlags::SPECIAL), Some(attached));
		let promoted = packed.with_entity(70_001);
		assert_eq!(promoted.entity_place(), Some(70_001));
		assert_eq!(promoted.attached_run(), None, "the run is in the chunk's record now");
		assert_eq!(
			(promoted.sprite(), promoted.kind(), promoted.flags()),
			(packed.sprite(), packed.kind(), packed.flags())
		);
		assert_eq!(packed.entity_place(), None);
	}
}
