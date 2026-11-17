//! The engine functions behind the Lua class of a window and the open-window and close-window calls of a character: reading a window of the map, the
//! toggle with its edits, the lock setters, and the task a character is given (spec: sim/world-interaction.md WI11, WI12).
//!
//! A window is read from and written to the map by its place (the square and the place in the square's list); the Lua object only names that place.

use pz_actors::placement::Facing;
use pz_actors::{WindowClimb, WindowTask, WindowTaskKind};
use pz_entities::hecs::Entity;
use pz_lua::Exception;
use pz_world::edit::WorldEdit;
use pz_world::{
	ObjectKind, SquarePos, WindowFound, WindowState, WindowToggle, WindowToggleFacts,
	set_window_state_edit, toggle_window, toggle_window_edits, window_at,
};

use crate::support::door_calls::apply;
use crate::support::host::{Host, fail};
use crate::support::map_squares::position_of;
use crate::support::target::{Square, Target};

/// The place of a window of the map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WindowPlace {
	pub square: SquarePos,
	pub index: usize,
}

impl WindowPlace {
	/// The place of the Lua object `object` names, when it is a window of the map.
	pub fn of_object(
		host: &Host,
		object: u32,
	) -> Result<WindowPlace, Exception> {
		let place = host
			.object_book()
			.map_place_of(object)
			.filter(|place| place.kind == ObjectKind::Window)
			.ok_or_else(|| fail("the object is not a window of the map"))?;
		Ok(WindowPlace {
			square: position_of(place.square),
			index: place.index,
		})
	}

	/// The window the target names.
	pub fn of_target(
		host: &Host,
		target: Target,
	) -> Result<WindowPlace, Exception> {
		match target {
			Target::Object(object) => WindowPlace::of_object(host, object),
			_ => Err(fail("the argument is not a window")),
		}
	}
}

/// The window at `place`, read from the map.
pub fn read_window(
	host: &Host,
	place: WindowPlace,
) -> Result<WindowFound, Exception> {
	let terrain = host.terrain().ok_or_else(|| fail("there is no map"))?;
	let world = terrain.read();
	window_at(&*world, place.square, place.index)
		.ok_or_else(|| fail("the object is not a window any more"))
}

/// `ToggleWindow(character)`: the rule of WI11 over the window at `place`, then the edits it asks for.
pub fn toggle(
	host: &Host,
	place: WindowPlace,
	character: Target,
) -> Result<WindowToggle, Exception> {
	let terrain = host.terrain().ok_or_else(|| fail("there is no map"))?;
	let (result, edits) = {
		let world = terrain.read();
		let window = window_at(&*world, place.square, place.index)
			.ok_or_else(|| fail("the object is not a window any more"))?;
		// pzr:dev D561 the house alarm check of an opening is not run (no alarm rule exists yet), so the option that lets zombies set it off is not read either; the result carries whether the check was due
		let facts = WindowToggleFacts {
			window: window.state,
			by_zombie: matches!(character, Target::Zombie(_)),
			zombies_trigger_alarms: false,
		};
		let result = toggle_window(&facts);
		let edits = toggle_window_edits(&*world, &window, &result);
		(result, edits)
	};
	apply(host, edits)?;
	Ok(result)
}

/// Sets part of the window's state: a lock.
pub fn change_state(
	host: &Host,
	place: WindowPlace,
	change: impl FnOnce(WindowState) -> WindowState,
) -> Result<(), Exception> {
	let window = read_window(host, place)?;
	let state = change(window.state);
	if state == window.state {
		return Ok(());
	}
	apply(host, vec![set_window_state_edit(&window, state)])
}

/// The edits are applied to the map at once.
pub fn apply_edits(
	host: &Host,
	edits: Vec<WorldEdit>,
) -> Result<(), Exception> {
	apply(host, edits)
}

/// The compass angle (east 0, south a quarter turn) a character at `at` faces to look straight across the window's edge: along the edge's normal, toward
/// the far side.
pub fn angle_across(
	window: &WindowFound,
	at: (f64, f64),
) -> f64 {
	use std::f64::consts::{FRAC_PI_2, PI};
	let square = window.site.square;
	if window.site.north {
		if at.1 < f64::from(square.y) {
			FRAC_PI_2
		} else {
			-FRAC_PI_2
		}
	} else if at.0 < f64::from(square.x) {
		0.0
	} else {
		PI
	}
}

/// Turns the character to face the window at `place` and returns the window.
pub fn face_window(
	host: &Host,
	character: Entity,
	place: WindowPlace,
) -> Result<WindowFound, Exception> {
	let window = read_window(host, place)?;
	let at = host.position(Target::Player(character));
	let angle = angle_across(&window, (at[0], at[1]));
	host.world_mut()?.insert_part(character, Facing(angle)).map_err(fail)?;
	Ok(window)
}

/// `openWindow(window)` and `closeWindow(window)`: the character is given the task, faces the window, and the animation plugin starts the state.
pub fn give_task(
	host: &Host,
	character: Entity,
	place: WindowPlace,
	kind: WindowTaskKind,
) -> Result<(), Exception> {
	let window = face_window(host, character, place)?;
	let square = window.site.square;
	let task =
		WindowTask::new(kind, [square.x, square.y, square.z], window.site.index, window.site.north);
	host.world_mut()?.insert_part(character, task).map_err(fail)
}

/// `climbThroughWindow(window)`: the character faces the window and the animation plugin starts the climb state and moves it through.
pub fn give_climb(
	host: &Host,
	character: Entity,
	place: WindowPlace,
) -> Result<(), Exception> {
	let window = face_window(host, character, place)?;
	let square = window.site.square;
	let climb =
		WindowClimb::new([square.x, square.y, square.z], window.site.index, window.site.north);
	host.world_mut()?.insert_part(character, climb).map_err(fail)
}

/// The square of a character: the one it stands on.
pub fn square_of(
	host: &Host,
	character: Entity,
) -> Square {
	let [x, y, z] = host.position(Target::Player(character));
	Square {
		x: x.floor() as i32,
		y: y.floor() as i32,
		z: z.floor() as i32,
	}
}

#[cfg(test)]
mod tests {
	use pz_world::{WindowSite, WindowSprite};

	use super::*;

	fn window(north: bool) -> WindowFound {
		WindowFound {
			site: WindowSite {
				square: SquarePos::new(10, 20, 0),
				index: 1,
				north,
			},
			sprite: WindowSprite {
				id: pz_world::SpriteId(0),
				open_offset: None,
			},
			state: WindowState::default(),
		}
	}

	// spec: WI12: on entry the player faces the window: across a north edge toward the far side, across a west edge toward the far side.
	#[test]
	fn the_player_faces_across_the_edge_from_whichever_side_it_stands() {
		use std::f64::consts::{FRAC_PI_2, PI};
		let north = window(true);
		assert_eq!(angle_across(&north, (10.5, 19.6)), FRAC_PI_2);
		assert_eq!(angle_across(&north, (10.5, 20.4)), -FRAC_PI_2);
		let west = window(false);
		assert_eq!(angle_across(&west, (9.6, 20.5)), 0.0);
		assert_eq!(angle_across(&west, (10.4, 20.5)), PI);
	}
}
