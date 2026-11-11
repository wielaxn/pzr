//! The player in a room: the rooms that count as the player's and the wall runs that are cut for them (cutaway.md C1 to C3).

use super::Player;
use super::flags::CutFlags;
use super::runs::{Direction, Run, occluded_rooms, runs_on_level};
use super::squares::{Place, RoomKey, SquareMap};

/// C1: the block of squares around the player that is searched for rooms reaches this far from the player's position.
const ROOM_SEARCH_REACH: f64 = 1.5;

/// C1, C28: the rooms (a roof room counts as one) that count as the player's: his own and those of the squares around him that he can see and that lie in
/// front of him. Empty when his own square has no room.
pub fn players_rooms(
	map: &SquareMap,
	player: &Player,
) -> Vec<RoomKey> {
	let own = player.square();
	if map.cutaway_room_of(own.0, own.1, own.2).is_none() {
		return Vec::new();
	}
	let (px, py) = (player.x, player.y);
	let mut rooms = Vec::new();
	for x in whole_squares(px - ROOM_SEARCH_REACH, px + ROOM_SEARCH_REACH) {
		for y in whole_squares(py - ROOM_SEARCH_REACH, py + ROOM_SEARCH_REACH) {
			let place = (x, y, player.level);
			let Some(square) = map.get(x, y, player.level) else {
				continue;
			};
			let Some(room) = square.cutaway_room() else {
				continue;
			};
			if rooms.contains(&room) || !(map.can_see(x, y, player.level) || place == own) {
				continue;
			}
			if place == own || player.has_in_front(f64::from(x) + 0.5, f64::from(y) + 0.5) {
				rooms.push(room);
			}
		}
	}
	rooms
}

/// The whole numbers from the integer part of `low` to the integer part of `high`, both included (the game truncates).
fn whole_squares(
	low: f64,
	high: f64,
) -> std::ops::RangeInclusive<i32> {
	(low as i32)..=(high as i32)
}

/// C3: the squares of the wall runs that occlude one of the player's rooms and have a seen square of that room behind them.
pub fn interior_flags(
	map: &SquareMap,
	player: &Player,
	rooms: &[RoomKey],
) -> CutFlags {
	let mut flags = CutFlags::default();
	for direction in Direction::BOTH {
		for run in runs_on_level(map, player.level, direction) {
			if occluded_rooms(map, &run).iter().any(|r| rooms.contains(r)) {
				flag_squares_with_a_seen_room_behind(map, &run, rooms, &mut flags);
			}
		}
	}
	flags
}

fn flag_squares_with_a_seen_room_behind(
	map: &SquareMap,
	run: &Run,
	rooms: &[RoomKey],
	flags: &mut CutFlags,
) {
	for place in run.places() {
		let Some(square) = map.get(place.0, place.1, place.2) else {
			continue;
		};
		if square.has_objects() && has_seen_room_behind(map, place, run.direction, rooms) {
			flags.add(place, run.direction.flag());
			if square.walls.corner_post {
				flags.add(place, Direction::North.flag() | Direction::West.flag());
			}
		}
	}
}

/// One of the six squares behind the wall has an object, could be seen by the player and is in one of his rooms.
fn has_seen_room_behind(
	map: &SquareMap,
	place: Place,
	direction: Direction,
	rooms: &[RoomKey],
) -> bool {
	direction.occluded_offsets().iter().any(|(dx, dy)| {
		map.get(place.0 + dx, place.1 + dy, place.2).is_some_and(|behind| {
			behind.has_objects()
				&& behind.cutaway_room().is_some_and(|room| rooms.contains(&room))
				&& map.could_see(place.0 + dx, place.1 + dy, place.2)
		})
	})
}
