//! Which doors a recorded toggle sets swinging: every object whose picture and open flag change in the same list of edits.

use crate::edit::WorldEdit;
use crate::view::{ObjectState, SpriteId, SquarePos};

/// A door that begins to swing because of a toggle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SwingStart {
	pub pos: SquarePos,
	pub index: usize,
	/// The picture the door shows now.
	pub sprite: SpriteId,
	/// The door is open now.
	pub opening: bool,
}

/// The doors of `edits` that show a new picture and have their open flag set in the same list (each leaf of a double door, OA2).
pub fn swing_starts(edits: &[WorldEdit]) -> Vec<SwingStart> {
	edits
		.iter()
		.filter_map(|edit| match edit {
			WorldEdit::ReplaceSprite {
				pos,
				index,
				sprite,
			} => open_flag_set_for(edits, *pos, *index).map(|opening| SwingStart {
				pos: *pos,
				index: *index,
				sprite: *sprite,
				opening,
			}),
			_ => None,
		})
		.collect()
}

fn open_flag_set_for(
	edits: &[WorldEdit],
	pos: SquarePos,
	index: usize,
) -> Option<bool> {
	edits.iter().find_map(|edit| match edit {
		WorldEdit::SetObjectState {
			pos: at,
			index: place,
			state: ObjectState::Door(door),
		} if *at == pos && *place == index => Some(door.open),
		_ => None,
	})
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::object_state::DoorState;

	// spec: OA2: a door's picture and open flag change in one toggle; a lock change alone starts no swing.
	#[test]
	fn a_picture_change_with_an_open_flag_starts_a_swing_and_a_lock_change_does_not() {
		let here = SquarePos::new(3, 4, 0);
		let there = SquarePos::new(5, 4, 0);
		let edits = [
			WorldEdit::SetObjectState {
				pos: here,
				index: 1,
				state: ObjectState::Door(DoorState::unlocked(true)),
			},
			WorldEdit::ReplaceSprite {
				pos: here,
				index: 1,
				sprite: SpriteId(7),
			},
			WorldEdit::SetObjectState {
				pos: there,
				index: 0,
				state: ObjectState::Door(DoorState::unlocked(false)),
			},
		];
		assert_eq!(
			swing_starts(&edits),
			vec![SwingStart {
				pos: here,
				index: 1,
				sprite: SpriteId(7),
				opening: true
			}]
		);
	}
}
