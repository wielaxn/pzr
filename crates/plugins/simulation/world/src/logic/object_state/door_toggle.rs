//! A character's toggle of a door: what the engine function behind the interact key and the shipped open-door action does, in order
//! (spec `spec/sim/world-interaction.md` WI5 to WI9). A pure function of the door's state and the facts of the character and the
//! squares round it; the caller gathers the facts, applies the result and plays the sounds.

use super::door::{DoorLock, DoorState, NO_KEY_NUMBER};

/// A sound of a door, named by what it is; the caller prefixes the door sprite's own sound name (the audio pass plays it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DoorSound {
	Open,
	Close,
	Locked,
	Unlock,
	Blocked,
}

/// The line of text that shows over the player when a toggle is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DoorWarning {
	Barricaded,
	Blocked,
}

/// WI5 step 6: what a garage door asks of the player's side instead of a key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GarageSide {
	/// The door's sprite has the property that marks the inside as the larger coordinates.
	pub has_interior_side: bool,
	/// The player stands on the larger-coordinate side of the door's line (`y >= door y` on a north edge, `x >= door x` on a west edge).
	pub player_on_larger_side: bool,
}

impl GarageSide {
	/// A sprite with the interior mark unlocks from the larger side; one without, from the other.
	fn lets_the_player_in(&self) -> bool {
		self.has_interior_side == self.player_on_larger_side
	}
}

/// What the toggle reads besides the door's state.
#[derive(Debug, Clone, Copy)]
pub struct DoorToggleFacts<'a> {
	pub door: DoorState,
	/// The door's sprite is flagged to stay locked from inside (prison and heavy metal doors).
	pub force_locked: bool,
	/// A gate: a door that counts as a fence and is unlocked by every toggle (WI8).
	pub hoppable: bool,
	/// The door is a garage door (WI5 step 6).
	pub garage: Option<GarageSide>,
	/// The key number of the building the door belongs to: of the one building on one side of the door, or of the building on the side of a
	/// force-locked door. `None` where the door has no building.
	pub building_key: Option<i32>,
	/// The character is a player standing in the room of either side of the door (WI5 step 3). A character that is not a player is not.
	pub player_in_room_of_door: bool,
	/// The numbers of the keys the character carries, loose or on a ring.
	pub keys: &'a [i32],
	/// The door, or any leaf that opens with it, is blocked by a solid square or a tree (WI8).
	pub obstructed: bool,
}

/// What one toggle came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoorToggle {
	/// The door's state afterwards. A refused toggle can still have changed it: the key number was filled in, a plain lock became a lock by
	/// key, a gate was unlocked, a key unlocked the door and the obstruction then stopped it.
	pub door: DoorState,
	/// The door opened or closed; the sprite, the lighting and the leaves of the door follow.
	pub flipped: bool,
	pub sounds: Vec<DoorSound>,
	pub warning: Option<DoorWarning>,
	/// A refused door is shaken.
	pub shake: bool,
}

impl DoorToggle {
	fn refused(
		door: DoorState,
		sound: DoorSound,
		warning: Option<DoorWarning>,
	) -> DoorToggle {
		DoorToggle {
			door,
			flipped: false,
			sounds: vec![sound],
			warning,
			shake: true,
		}
	}
}

/// WI5: the toggle, step by step.
pub fn toggle_door(facts: &DoorToggleFacts<'_>) -> DoorToggle {
	let mut door = facts.door;
	if door.barricade.is_some() {
		return DoorToggle::refused(door, DoorSound::Blocked, Some(DoorWarning::Barricaded));
	}
	if facts.hoppable {
		door.lock = DoorLock::Unlocked;
	}
	fill_key_number(&mut door, facts.building_key);
	turn_plain_lock_into_key_lock(&mut door);
	if facts.player_in_room_of_door && !facts.force_locked {
		door.lock = DoorLock::Unlocked;
	}
	let mut sounds = Vec::new();
	if !door.open && door.lock != DoorLock::Unlocked {
		if !unlocks_for(facts, &door) {
			return DoorToggle::refused(door, DoorSound::Locked, None);
		}
		door.lock = DoorLock::Unlocked;
		sounds.push(DoorSound::Unlock);
	}
	finish_toggle(door, sounds, facts.obstructed)
}

/// What the toggle of a player-built door reads (WI9).
#[derive(Debug, Clone, Copy)]
pub struct ThumpableToggleFacts<'a> {
	pub door: DoorState,
	/// The player stands on an exterior square (no room round it).
	pub player_outdoors: bool,
	/// The numbers of the keys the player carries.
	pub keys: &'a [i32],
	/// The door, or a leaf that opens with it, is blocked.
	pub obstructed: bool,
}

/// WI9: the toggle of a player-built door. It refuses when barricaded; a lock by key holds a player outdoors that has no key of the door's number, and
/// the key unlocks it; a plain lock holds a player outdoors; a player inside opens either; the flip clears both locks.
pub fn toggle_thumpable_door(facts: &ThumpableToggleFacts<'_>) -> DoorToggle {
	let mut door = facts.door;
	if door.barricade.is_some() {
		return DoorToggle::refused(door, DoorSound::Blocked, Some(DoorWarning::Barricaded));
	}
	let mut sounds = Vec::new();
	if !door.open && door.lock != DoorLock::Unlocked {
		match (door.lock, door.is_opened_by(facts.keys), facts.player_outdoors) {
			(DoorLock::LockedByKey, true, _) => {
				door.lock = DoorLock::Unlocked;
				sounds.push(DoorSound::Unlock);
			}
			(_, _, true) => return DoorToggle::refused(door, DoorSound::Locked, None),
			_ => {}
		}
	}
	finish_toggle(door, sounds, facts.obstructed)
}

/// Steps 7 and 8 of WI5, shared: an obstructed door says so, any other flips with both locks cleared.
fn finish_toggle(
	mut door: DoorState,
	mut sounds: Vec<DoorSound>,
	obstructed: bool,
) -> DoorToggle {
	if obstructed {
		sounds.push(DoorSound::Blocked);
		return DoorToggle {
			door,
			flipped: false,
			sounds,
			warning: Some(DoorWarning::Blocked),
			shake: false,
		};
	}
	door.lock = DoorLock::Unlocked;
	door.open = !door.open;
	sounds.push(if door.open {
		DoorSound::Open
	} else {
		DoorSound::Close
	});
	DoorToggle {
		door,
		flipped: true,
		sounds,
		warning: None,
		shake: false,
	}
}

/// Step 2: a door that has no key number takes the building's.
fn fill_key_number(
	door: &mut DoorState,
	building_key: Option<i32>,
) {
	if let (NO_KEY_NUMBER, Some(number)) = (door.key_number, building_key) {
		door.key_number = number;
	}
}

/// Step 2: a door that is locked and has a key number is locked by key.
fn turn_plain_lock_into_key_lock(door: &mut DoorState) {
	if door.lock == DoorLock::Locked && door.key_number != NO_KEY_NUMBER {
		door.lock = DoorLock::LockedByKey;
	}
}

/// Steps 4 to 6: whether a closed, locked door gives way: a garage door to the player's side, any other to a key of its number.
fn unlocks_for(
	facts: &DoorToggleFacts<'_>,
	door: &DoorState,
) -> bool {
	match facts.garage {
		Some(side) => side.lets_the_player_in(),
		None => door.is_opened_by(facts.keys),
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const NUMBER: i32 = 4242;

	fn closed(lock: DoorLock) -> DoorState {
		DoorState {
			lock,
			key_number: NUMBER,
			..DoorState::unlocked(false)
		}
	}

	fn facts(door: DoorState) -> DoorToggleFacts<'static> {
		DoorToggleFacts {
			door,
			force_locked: false,
			hoppable: false,
			garage: None,
			building_key: None,
			player_in_room_of_door: false,
			keys: &[],
			obstructed: false,
		}
	}

	fn opened_and_unlocked(result: &DoorToggle) {
		assert!(result.flipped && result.door.open);
		assert_eq!(result.door.lock, DoorLock::Unlocked);
	}

	// spec: WI5 step 1.
	#[test]
	fn a_barricaded_door_refuses_with_a_warning_and_a_shake_and_changes_nothing() {
		let door = DoorState {
			barricade: Some(crate::object_state::Barricade::empty()),
			lock: DoorLock::Locked,
			..DoorState::unlocked(false)
		};
		let result = toggle_door(&facts(door));
		assert_eq!(result.door, door);
		assert_eq!(result.sounds, [DoorSound::Blocked]);
		assert_eq!(result.warning, Some(DoorWarning::Barricaded));
		assert!(result.shake && !result.flipped);
	}

	// spec: WI5 step 2, WI7 (plain lock, outdoor side, no key: refused, and the door becomes locked by key).
	#[test]
	fn a_plain_lock_with_a_key_number_turns_into_a_lock_by_key_and_refuses_without_the_key() {
		let result = toggle_door(&facts(closed(DoorLock::Locked)));
		assert!(!result.flipped);
		assert_eq!(result.door.lock, DoorLock::LockedByKey);
		assert_eq!(result.sounds, [DoorSound::Locked]);
		assert!(result.shake && result.warning.is_none());
	}

	// spec: WI5 step 2: the key number comes from the building when the door has none.
	#[test]
	fn a_door_with_no_key_number_takes_the_buildings_and_keeps_it() {
		let door = DoorState {
			key_number: NO_KEY_NUMBER,
			..closed(DoorLock::Locked)
		};
		let result = toggle_door(&DoorToggleFacts {
			building_key: Some(77),
			..facts(door)
		});
		assert_eq!(result.door.key_number, 77);
		assert_eq!(result.door.lock, DoorLock::LockedByKey);
	}

	// spec: WI5 step 5: a plain lock on a door with no key number and none from a building stays a plain lock; a key without a number fits nothing.
	#[test]
	fn a_plain_lock_with_no_key_number_refuses_and_stays_plain_whatever_keys_are_carried() {
		let door = DoorState {
			key_number: NO_KEY_NUMBER,
			..closed(DoorLock::Locked)
		};
		let result = toggle_door(&DoorToggleFacts {
			keys: &[NO_KEY_NUMBER],
			..facts(door)
		});
		assert_eq!(result.door.lock, DoorLock::Locked);
		assert!(!result.flipped);
	}

	// spec: WI5 step 3, WI7 rows 2 and 5: from the room side both kinds of lock open and clear with no key.
	#[test]
	fn the_player_inside_the_room_opens_either_lock_and_clears_both() {
		for lock in [DoorLock::Locked, DoorLock::LockedByKey] {
			let result = toggle_door(&DoorToggleFacts {
				player_in_room_of_door: true,
				..facts(closed(lock))
			});
			opened_and_unlocked(&result);
			assert_eq!(result.sounds, [DoorSound::Open]);
		}
	}

	// spec: WI5 step 3: a force-locked door does not give way to the inside rule.
	#[test]
	fn a_force_locked_door_is_not_opened_from_inside() {
		let result = toggle_door(&DoorToggleFacts {
			player_in_room_of_door: true,
			force_locked: true,
			..facts(closed(DoorLock::LockedByKey))
		});
		assert!(!result.flipped);
		assert_eq!(result.door.lock, DoorLock::LockedByKey);
	}

	// spec: WI5 step 4, WI7 rows 6 and 7: outdoors with no key or another number the lock by key holds.
	#[test]
	fn a_lock_by_key_refuses_no_key_and_a_key_of_another_number() {
		for keys in [&[][..], &[NUMBER + 1][..]] {
			let result = toggle_door(&DoorToggleFacts {
				keys,
				..facts(closed(DoorLock::LockedByKey))
			});
			assert!(!result.flipped);
			assert_eq!(result.door.lock, DoorLock::LockedByKey);
			assert_eq!(result.sounds, [DoorSound::Locked]);
		}
	}

	// spec: WI5 step 4, WI7 rows 4 and 8: the key of the door's number unlocks it; the sounds are Unlock then Open.
	#[test]
	fn the_key_of_the_doors_number_unlocks_and_opens_it_for_both_locks() {
		for lock in [DoorLock::Locked, DoorLock::LockedByKey] {
			let result = toggle_door(&DoorToggleFacts {
				keys: &[1, NUMBER],
				..facts(closed(lock))
			});
			opened_and_unlocked(&result);
			assert_eq!(result.sounds, [DoorSound::Unlock, DoorSound::Open]);
		}
	}

	// spec: WI5 last rule, WI7 row 1: the next toggle closes the door and it stays unlocked, with no key.
	#[test]
	fn an_open_door_closes_with_no_key_and_stays_unlocked() {
		let open = DoorState {
			open: true,
			..closed(DoorLock::Unlocked)
		};
		let result = toggle_door(&facts(open));
		assert!(result.flipped && !result.door.open);
		assert_eq!(result.door.lock, DoorLock::Unlocked);
		assert_eq!(result.sounds, [DoorSound::Close]);
	}

	// spec: WI5 step 6: a garage door asks for the side, not a key.
	#[test]
	fn a_garage_door_opens_from_the_side_its_sprite_names_and_refuses_the_other() {
		for (has_interior_side, player_on_larger_side, opens) in
			[(true, true, true), (true, false, false), (false, false, true), (false, true, false)]
		{
			let result = toggle_door(&DoorToggleFacts {
				garage: Some(GarageSide {
					has_interior_side,
					player_on_larger_side,
				}),
				keys: &[NUMBER],
				..facts(closed(DoorLock::LockedByKey))
			});
			assert_eq!(result.flipped, opens, "{has_interior_side} {player_on_larger_side}");
		}
	}

	// spec: WI5 steps 6 to 8, WI8: an obstructed door says Blocked and shows the warning, with no shake; it does not move.
	#[test]
	fn an_obstructed_door_stays_as_it_was_and_warns() {
		let result = toggle_door(&DoorToggleFacts {
			obstructed: true,
			..facts(closed(DoorLock::Unlocked))
		});
		assert!(!result.flipped && !result.door.open);
		assert_eq!(result.sounds, [DoorSound::Blocked]);
		assert_eq!(result.warning, Some(DoorWarning::Blocked));
		assert!(!result.shake);
	}

	// spec: WI8: a gate is unlocked by every toggle.
	#[test]
	fn a_gate_is_unlocked_by_the_toggle_and_opens() {
		let result = toggle_door(&DoorToggleFacts {
			hoppable: true,
			..facts(closed(DoorLock::LockedByKey))
		});
		opened_and_unlocked(&result);
	}

	// spec: WI8: a door opened with the key and then stopped by an obstruction stays unlocked.
	#[test]
	fn a_key_unlocks_even_when_the_obstruction_then_stops_the_door() {
		let result = toggle_door(&DoorToggleFacts {
			keys: &[NUMBER],
			obstructed: true,
			..facts(closed(DoorLock::LockedByKey))
		});
		assert!(!result.flipped);
		assert_eq!(result.door.lock, DoorLock::Unlocked);
		assert_eq!(result.sounds, [DoorSound::Unlock, DoorSound::Blocked]);
	}

	fn thumpable(
		lock: DoorLock,
		keys: &'static [i32],
		player_outdoors: bool,
	) -> ThumpableToggleFacts<'static> {
		ThumpableToggleFacts {
			door: closed(lock),
			player_outdoors,
			keys,
			obstructed: false,
		}
	}

	// spec: WI9: a player outdoors is held by either lock; a player inside opens either one and the flip clears both.
	#[test]
	fn a_built_door_holds_a_player_outdoors_and_gives_way_to_one_inside() {
		for lock in [DoorLock::Locked, DoorLock::LockedByKey] {
			let outdoors = toggle_thumpable_door(&thumpable(lock, &[], true));
			assert!(!outdoors.flipped && outdoors.shake, "{lock:?}");
			assert_eq!(outdoors.sounds, [DoorSound::Locked]);
			let inside = toggle_thumpable_door(&thumpable(lock, &[], false));
			opened_and_unlocked(&inside);
		}
	}

	// spec: WI9: the key of the door's number unlocks a lock by key for a player outdoors.
	#[test]
	fn the_key_opens_a_built_door_locked_by_key_from_outdoors() {
		let result = toggle_thumpable_door(&thumpable(DoorLock::LockedByKey, &[NUMBER], true));
		opened_and_unlocked(&result);
		assert_eq!(result.sounds, [DoorSound::Unlock, DoorSound::Open]);
	}

	// spec: WI9: a barricaded built door refuses; an obstructed one says Blocked.
	#[test]
	fn a_barricaded_or_obstructed_built_door_does_not_move() {
		let barred = ThumpableToggleFacts {
			door: DoorState {
				barricade: Some(crate::object_state::Barricade::empty()),
				..closed(DoorLock::Unlocked)
			},
			..thumpable(DoorLock::Unlocked, &[], false)
		};
		assert_eq!(toggle_thumpable_door(&barred).warning, Some(DoorWarning::Barricaded));
		let blocked = ThumpableToggleFacts {
			obstructed: true,
			..thumpable(DoorLock::Unlocked, &[], false)
		};
		let result = toggle_thumpable_door(&blocked);
		assert!(!result.flipped);
		assert_eq!(result.warning, Some(DoorWarning::Blocked));
	}
}
