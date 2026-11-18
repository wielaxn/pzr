//! The engine functions behind the Lua class of a door and the interact key: the toggle with its keys, the silent flip and the lock setters, over the
//! map's doors (spec: sim/world-interaction.md WI5 to WI8).
//!
//! A door is read from and written to the map by its place (the square and the place in the square's list); the Lua object only names that place.

use pz_items::inventory::{ItemClass, SearchScope};
use pz_lua::Exception;
use pz_world::edit::{WorldCommands, WorldEdit};
use pz_world::{
	door_at, flip_one_leaf_edits, swing_starts, toggle_door, toggle_edits, toggle_facts, DoorFound,
	DoorLock, DoorState, DoorToggle, ObjectState, SquarePos, SwingStart, Toggler,
	WorldView,
};

use crate::support::host::{fail, Host};
use crate::support::map_squares::position_of;
use crate::support::target::{Square, Target};

/// The place of a door of the map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DoorPlace {
	pub square: SquarePos,
	pub index: usize,
}

impl DoorPlace {
	/// The place of the Lua object `object` names, when it is a door of the map.
	pub fn of_object(
		host: &Host,
		object: u32,
	) -> Result<DoorPlace, Exception> {
		let place = host
			.object_book()
			.map_place_of(object)
			.ok_or_else(|| fail("the object is not part of the map"))?;
		Ok(DoorPlace {
			square: position_of(place.square),
			index: place.index,
		})
	}
}

/// The door at `place`, read from the map.
pub fn read_door(
	host: &Host,
	place: DoorPlace,
) -> Result<DoorFound, Exception> {
	let terrain = host.terrain().ok_or_else(|| fail("there is no map"))?;
	let world = terrain.read();
	door_at(&*world, place.square, place.index)
		.ok_or_else(|| fail("the object is not a door any more"))
}

/// Where a character stands, as the toggle reads it.
fn toggler_of(
	host: &Host,
	character: Target,
) -> Result<Toggler, Exception> {
	let at = host.position(character);
	let is_player = match &character {
		Target::Player(_) => {
			let world = host.world()?;
			host.class_of(&world, character) == "IsoPlayer"
		}
		_ => false,
	};
	Ok(Toggler {
		square: position_of(Square {
			x: at[0].floor() as i32,
			y: at[1].floor() as i32,
			z: at[2].round() as i32,
		}),
		at: (at[0], at[1]),
		is_player,
	})
}

/// The numbers of the keys a character carries, loose and on rings (spec WI6: what `haveThisKeyId` looks through).
pub fn key_numbers_of(
	host: &Host,
	character: Target,
) -> Vec<i32> {
	let Target::Player(entity) = character else {
		return Vec::new();
	};
	let Ok(world) = host.world() else {
		return Vec::new();
	};
	let Ok(inventory) = world.inventory_of(entity) else {
		return Vec::new();
	};
	let store = world.items();
	store
		.search_order(inventory, SearchScope::WithBags)
		.into_iter()
		.map(|item| store.item(item))
		.filter(|item| item.class() == ItemClass::Key)
		.map(|item| item.fields().key_id())
		.collect()
}

/// What `ToggleDoor(character)` did: the result of the rules, with the world already changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoorToggled(pub DoorToggle);

/// `ToggleDoor(character)`: the rules of WI5 over the door at `place`, then the edits they ask for.
pub fn toggle(
	host: &Host,
	place: DoorPlace,
	character: Target,
) -> Result<DoorToggled, Exception> {
	let terrain = host.terrain().ok_or_else(|| fail("there is no map"))?;
	let keys = key_numbers_of(host, character);
	let toggler = toggler_of(host, character)?;
	let (result, edits) = {
		let world = terrain.read();
		let door = door_at(&*world, place.square, place.index)
			.ok_or_else(|| fail("the object is not a door any more"))?;
		let facts = toggle_facts(&*world, &door, &toggler, &keys);
		let result = toggle_door(&facts);
		let edits = toggle_edits(&*world, &door, &result);
		(result, edits)
	};
	// pzr:dev D516 the sounds, the warning text over the player, the shake and the music events of a toggle are not played or shown: the result carries them for the audio pass and the interface
	apply_and_swing(host, edits)?;
	Ok(DoorToggled(result))
}

/// `couldBeOpen(character)`: whether the toggle would open or close the door for this character, with nothing changed.
pub fn could_be_open(
	host: &Host,
	place: DoorPlace,
	character: Target,
) -> Result<bool, Exception> {
	let keys = key_numbers_of(host, character);
	let toggler = toggler_of(host, character)?;
	let terrain = host.terrain().ok_or_else(|| fail("there is no map"))?;
	let world = terrain.read();
	let door = door_at(&*world, place.square, place.index)
		.ok_or_else(|| fail("the object is not a door any more"))?;
	Ok(toggle_door(&toggle_facts(&*world, &door, &toggler, &keys)).flipped)
}

/// `ToggleDoorSilent()`: one leaf flips, with no test of key, obstruction or lock.
pub fn toggle_silently(
	host: &Host,
	place: DoorPlace,
) -> Result<(), Exception> {
	let terrain = host.terrain().ok_or_else(|| fail("there is no map"))?;
	let edits = {
		let world = terrain.read();
		let door = door_at(&*world, place.square, place.index)
			.ok_or_else(|| fail("the object is not a door any more"))?;
		flip_one_leaf_edits(&*world, &door)
	};
	apply_and_swing(host, edits)
}

/// Sets part of the door's state: the lock, the key number.
pub fn change_state(
	host: &Host,
	place: DoorPlace,
	change: impl FnOnce(DoorState) -> DoorState,
) -> Result<(), Exception> {
	let door = read_door(host, place)?;
	let state = change(door.state);
	if state == door.state {
		return Ok(());
	}
	apply(
		host,
		vec![WorldEdit::SetObjectState {
			pos: place.square,
			index: place.index,
			state: ObjectState::Door(state),
		}],
	)
}

/// `setLockedByKey(flag)`: the lock by key, and the plain lock with it (a lock by key is a lock too, WI6).
pub fn set_locked_by_key(
	state: DoorState,
	locked: bool,
) -> DoorState {
	DoorState {
		lock: if locked {
			DoorLock::LockedByKey
		} else {
			DoorLock::Unlocked
		},
		..state
	}
}

/// `setLocked(flag)`: the plain lock. Taking it off a door locked by key takes that off too.
// pzr:dev D510 a door has one lock state: setLocked(false) on a door locked by key unlocks it, where the original keeps the lock-by-key flag
pub fn set_locked(
	state: DoorState,
	locked: bool,
) -> DoorState {
	let lock = match (locked, state.lock) {
		(true, DoorLock::Unlocked) => DoorLock::Locked,
		(true, held) => held,
		(false, _) => DoorLock::Unlocked,
	};
	DoorState {
		lock,
		..state
	}
}

/// Applies the edits of a toggle to the map, now, and sets the doors they open or shut swinging (spec render/object-animations OA2).
fn apply_and_swing(
	host: &Host,
	edits: Vec<WorldEdit>,
) -> Result<(), Exception> {
	let starts = swing_starts(&edits);
	apply(host, edits)?;
	start_swings(host, &starts)
}

// pzr:dev D1322 a door whose sprite has no animated model (a garage door leaf) sets no animating flag; the stock's flag for it is known only from its source and stays set
/// Each door of `starts` begins its clip; a game without swing data (a server, a test) starts none.
fn start_swings(
	host: &Host,
	starts: &[SwingStart],
) -> Result<(), Exception> {
	if starts.is_empty() {
		return Ok(());
	}
	let names = with_view(host, |world| {
		starts.iter().map(|start| world.tiles().name(start.sprite).to_owned()).collect::<Vec<_>>()
	})?;
	let Some(swings) = host.swings() else {
		return Ok(());
	};
	let mut swings = swings.lock();
	for (start, name) in starts.iter().zip(&names) {
		swings.start(start.pos, start.index, name, start.opening);
	}
	Ok(())
}

/// Whether the door at `place` is swinging (`isAnimating`).
pub fn is_animating(
	host: &Host,
	place: DoorPlace,
) -> Result<bool, Exception> {
	Ok(host.swings().is_some_and(|swings| swings.lock().is_animating(place.square, place.index)))
}

/// Applies the edits to the map, now.
pub fn apply(
	host: &Host,
	edits: Vec<WorldEdit>,
) -> Result<(), Exception> {
	if edits.is_empty() {
		return Ok(());
	}
	let terrain = host.terrain().ok_or_else(|| fail("there is no map"))?;
	let mut commands = WorldCommands::new();
	edits.into_iter().for_each(|edit| commands.record(edit));
	let mut world = host.world_mut()?;
	let applied = terrain.write().apply(&mut commands, &mut world.runner.world);
	match applied.refused.first() {
		Some(refused) => {
			Err(fail(format!("the map refused an edit of a door: {:?}", refused.error)))
		}
		None => Ok(()),
	}
}

/// The world as a plain view for a read.
pub fn with_view<R>(
	host: &Host,
	read: impl FnOnce(&dyn WorldView) -> R,
) -> Result<R, Exception> {
	let terrain = host.terrain().ok_or_else(|| fail("there is no map"))?;
	let world = terrain.read();
	Ok(read(&*world))
}
