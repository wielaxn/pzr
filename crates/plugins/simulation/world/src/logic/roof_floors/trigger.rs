//! C31 a: the room a player standing over it fixes.

use pz_data_maps::Room;

use super::ground::Ground;
use crate::view::SquarePos;

/// The room below a player at `at`: the player's square is above the ground, is not a solid floor and has no room, and the first existing
/// square below it that holds a room names the room. An existing solid floor without a room ends the matter (the player falls to it).
pub(super) fn room_below<'a>(
	ground: &Ground<'a>,
	at: SquarePos,
) -> Option<&'a Room> {
	if at.z <= 0 || ground.is_solid_floor(at) || ground.room(at).is_some() {
		return None;
	}
	for z in (0..at.z).rev() {
		let below = SquarePos::new(at.x, at.y, z);
		if !ground.has_square(below) {
			continue;
		}
		if let Some(room) = ground.room(below) {
			return Some(room);
		}
		if ground.is_solid_floor(below) {
			return None;
		}
	}
	None
}
