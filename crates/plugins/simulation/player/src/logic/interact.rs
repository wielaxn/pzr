//! What the interact key does at the player's place (spec player-interaction PI3 to PI5, world-interaction WI2): the sides it looks at, what each
//! side holds, and which result wins.

use pz_collision::Side;
use pz_world::{
	DoorFound, SquarePos, WindowFound, WindowState, WorldView, door_on_edge, window_on_edge,
};

use crate::types::interact_side::{Facing8, sides_to_try};
use crate::types::interact_timer::Held;
use crate::types::{Found, InteractResult, WindowContext};

/// The player's place and what it does with the key, as the decision reads them.
#[derive(Debug, Clone, Copy)]
pub struct InteractInputs {
	pub square: SquarePos,
	/// Where in the square the player stands, each from 0 to 1.
	pub fraction: (f64, f64),
	pub facing: Facing8,
	pub held: Held,
	/// The shift key is down: the door results become curtain results, which are not built, so a door is not found.
	pub shift: bool,
}

/// PI3: looks at the sides in order and gives the result that wins, if any.
pub fn decide(
	world: &dyn WorldView,
	inputs: &InteractInputs,
) -> Option<Found> {
	let sides = sides_to_try(inputs.facing, inputs.fraction.0, inputs.fraction.1);
	let mut found = Vec::new();
	for (side, behind) in sides
		.in_front
		.iter()
		.map(|side| (*side, false))
		.chain(sides.behind.iter().map(|side| (*side, true)))
	{
		if let Some(result) = result_on_side(world, inputs, side) {
			found.push(Found {
				result,
				behind,
			});
		}
	}
	best_of(&found)
}

/// PI4, PI5: what one side gives. A door on the side's edge is toggled; with the shift key down it would be a curtain instead, and a gate (a door that
/// counts as a fence) held for the half second is climbed, not toggled. A window on the edge is opened, shut or climbed through by what its state and the
/// press allow ([`window_context`]).
fn result_on_side(
	world: &dyn WorldView,
	inputs: &InteractInputs,
	side: Side,
) -> Option<InteractResult> {
	// pzr:dev D514 the key finds doors and windows only: the window frames, curtains, seats, hutches, hooks, animals, hops, wall climbs, ladders and ropes of the original's table are built with their tasks, and so are the climb over a gate by a hold and the open door on the far edge of the next square
	if inputs.shift {
		return None;
	}
	if let Some(door) = door_on_side(world, inputs.square, side) {
		if door.sprite.hoppable && inputs.held.is_hold() {
			return None;
		}
		return Some(InteractResult::ToggleDoor {
			square: door.site.square,
			index: door.site.index,
		});
	}
	let window = window_on_side(world, inputs.square, side)?;
	let context = window_context(&window.state, inputs.held)?;
	Some(InteractResult::Window {
		context,
		square: window.site.square,
		index: window.site.index,
	})
}

/// The square that holds the edge `side` names for the standing square, and whether the edge is the north one: its own north or west edge, or the north
/// or west edge of the neighbour on the south or east.
fn edge_of_side(
	standing: SquarePos,
	side: Side,
) -> (SquarePos, bool) {
	match side {
		Side::North => (standing, true),
		Side::West => (standing, false),
		Side::South => (SquarePos::new(standing.x, standing.y + 1, standing.z), true),
		Side::East => (SquarePos::new(standing.x + 1, standing.y, standing.z), false),
	}
}

/// PI5: the door on the edge of the standing square that `side` names.
pub fn door_on_side(
	world: &dyn WorldView,
	standing: SquarePos,
	side: Side,
) -> Option<DoorFound> {
	let (holder, north) = edge_of_side(standing, side);
	door_on_edge(world, holder, north)
}

/// PI5: the window on the edge of the standing square that `side` names.
pub fn window_on_side(
	world: &dyn WorldView,
	standing: SquarePos,
	side: Side,
) -> Option<WindowFound> {
	let (holder, north) = edge_of_side(standing, side);
	window_on_edge(world, holder, north)
}

/// PI5, WI2 (measured: the stock's trials of a window in each state, tap and hold, from the room and from outdoors): what the key does at a window of this
/// state. A barricaded window gives nothing (the Lua event fires instead). A window with its glass out is climbed through by a tap and by a hold. A window
/// whose glass is broken and left is climbed through by a hold and a tap does nothing. An open window is shut by a tap and climbed through by a hold. A
/// shut window is opened by a tap and by a hold, unless it is permanently locked, which gives nothing.
pub fn window_context(
	window: &WindowState,
	held: Held,
) -> Option<WindowContext> {
	if window.barricade.is_some() {
		return None;
	}
	if window.glass_removed {
		return Some(WindowContext::ClimbThrough);
	}
	if window.smashed {
		return held.is_hold().then_some(WindowContext::ClimbThrough);
	}
	if window.open {
		return Some(if held.is_hold() {
			WindowContext::ClimbThrough
		} else {
			WindowContext::Close
		});
	}
	if window.permanently_locked {
		return None;
	}
	Some(WindowContext::Open)
}

/// PI3: the highest priority wins; a result found in front beats one behind unless the one behind has strictly higher priority; among equals the first
/// found wins.
pub fn best_of(found: &[Found]) -> Option<Found> {
	let mut best: Option<Found> = None;
	for candidate in found {
		best = Some(match best {
			None => *candidate,
			Some(held) if beats(candidate, &held) => *candidate,
			Some(held) => held,
		});
	}
	best
}

fn beats(
	candidate: &Found,
	held: &Found,
) -> bool {
	let (new, old) = (candidate.result.priority(), held.result.priority());
	match (candidate.behind, held.behind) {
		(false, true) => new >= old,
		_ => new > old,
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_world::ObjectKind;
	use pz_world::fake::{FlatObject, FlatWorld, flat_catalog_with_values};

	fn square(
		x: i32,
		y: i32,
	) -> SquarePos {
		SquarePos::new(x, y, 0)
	}

	fn found(
		x: i32,
		behind: bool,
	) -> Found {
		Found {
			result: InteractResult::ToggleDoor {
				square: square(x, 0),
				index: 1,
			},
			behind,
		}
	}

	// spec: PI3: among equal priorities the first found wins.
	#[test]
	fn among_equals_the_first_found_wins() {
		assert_eq!(best_of(&[found(1, false), found(2, false)]), Some(found(1, false)));
		assert_eq!(best_of(&[found(1, true), found(2, true)]), Some(found(1, true)));
	}

	// spec: PI3: a result in front beats an equal one behind, whichever came first.
	#[test]
	fn a_result_in_front_beats_an_equal_one_behind() {
		assert_eq!(best_of(&[found(1, true), found(2, false)]), Some(found(2, false)));
		assert_eq!(best_of(&[found(1, false), found(2, true)]), Some(found(1, false)));
	}

	#[test]
	fn nothing_found_is_nothing() {
		assert_eq!(best_of(&[]), None);
	}

	fn world() -> FlatWorld {
		let catalog = flat_catalog_with_values(&[
			("floor_0", &["solidfloor"], &[]),
			("door_n", &["doorN", "collideN"], &[]),
			("door_w", &["doorW", "collideW"], &[]),
			("gate_n", &["doorN", "collideN", "HoppableN"], &[]),
		]);
		let door = |name| FlatObject::of_kind(name, ObjectKind::Door);
		let floor = || FlatObject::plain("floor_0");
		FlatWorld::new(catalog)
			.with_square((5, 5, 0), &[floor(), door("door_n")])
			.with_square((5, 6, 0), &[floor()])
			.with_square((6, 5, 0), &[floor(), door("door_w")])
			.with_square((4, 5, 0), &[floor(), door("gate_n")])
	}

	fn inputs(
		standing: SquarePos,
		facing: Facing8,
		seconds: f64,
	) -> InteractInputs {
		InteractInputs {
			square: standing,
			fraction: (0.5, 0.5),
			facing,
			held: Held {
				seconds,
			},
			shift: false,
		}
	}

	// spec: PI5: the door on the player's own north edge, and (from the square to its south) the door on the neighbour's north edge.
	#[test]
	fn a_door_on_the_north_edge_is_found_from_both_sides() {
		let world = world();
		let from_south = decide(&world, &inputs(square(5, 5), Facing8::North, 0.1));
		let from_north = decide(&world, &inputs(square(5, 4), Facing8::South, 0.1));
		let expected = InteractResult::ToggleDoor {
			square: square(5, 5),
			index: 1,
		};
		assert_eq!(from_south.map(|f| f.result), Some(expected));
		assert_eq!(from_north.map(|f| f.result), Some(expected));
	}

	// spec: PI5: a door on the west edge is found from the east and from the west.
	#[test]
	fn a_door_on_the_west_edge_is_found_from_both_sides() {
		let world = world();
		assert!(decide(&world, &inputs(square(6, 5), Facing8::West, 0.1)).is_some());
		assert!(decide(&world, &inputs(square(5, 5), Facing8::East, 0.1)).is_some());
	}

	// spec: PI3: the door behind the player is found, marked behind; a door that is neither in front nor behind is not.
	#[test]
	fn a_door_behind_the_player_is_found_and_one_to_the_side_is_not() {
		let world = world();
		let behind = decide(&world, &inputs(square(5, 5), Facing8::South, 0.1)).expect("behind");
		assert!(behind.behind);
		assert!(decide(&world, &inputs(square(5, 4), Facing8::East, 0.1)).is_none());
	}

	// spec: PI3: facing north-west the north side is tried first, so the door north of the square is found with the fractions of either edge.
	#[test]
	fn a_diagonal_facing_finds_the_door_on_either_of_its_sides() {
		let world = world();
		let diagonal = decide(&world, &inputs(square(5, 5), Facing8::NorthWest, 0.1));
		assert_eq!(diagonal.map(|found| found.behind), Some(false));
	}

	// spec: PI5: a gate is toggled by a tap and climbed by a hold, which is not built here.
	#[test]
	fn a_gate_is_toggled_by_a_tap_and_left_to_the_climb_for_a_hold() {
		let world = world();
		let standing = square(4, 5);
		assert!(decide(&world, &inputs(standing, Facing8::North, 0.1)).is_some());
		assert!(decide(&world, &inputs(standing, Facing8::North, 0.6)).is_none());
	}

	// spec: PI4: the shift key turns the door result into a curtain result, which is not built.
	#[test]
	fn the_shift_key_takes_the_door_result_away() {
		let world = world();
		let shifted = InteractInputs {
			shift: true,
			..inputs(square(5, 5), Facing8::North, 0.1)
		};
		assert!(decide(&world, &shifted).is_none());
	}

	fn window_world() -> FlatWorld {
		let catalog = flat_catalog_with_values(&[
			("floor_0", &["solidfloor"], &[]),
			("win_w_0", &["WindowW"], &[("OpenTileOffset", "2")]),
		]);
		FlatWorld::new(catalog)
			.with_square(
				(8, 5, 0),
				&[FlatObject::plain("floor_0"), FlatObject::of_kind("win_w_0", ObjectKind::Window)],
			)
			.with_square((7, 5, 0), &[FlatObject::plain("floor_0")])
	}

	// spec: PI5: the window on the west edge of a square is found from the square to its east (facing west) and from the one to its west (facing east).
	#[test]
	fn a_shut_window_is_found_from_both_sides_and_opens_for_a_tap_and_a_hold() {
		let world = window_world();
		for (standing, facing) in [(square(8, 5), Facing8::West), (square(7, 5), Facing8::East)] {
			for seconds in [0.1, 0.6] {
				let found = decide(&world, &inputs(standing, facing, seconds)).expect("a window");
				assert_eq!(
					found.result,
					InteractResult::Window {
						context: WindowContext::Open,
						square: square(8, 5),
						index: 1,
					}
				);
			}
		}
	}

	// spec: WI2: no result for a barricaded window or a shut perma-locked one; a tap at a window with its glass broken and left gives nothing; the shift
	// key takes the window result away too.
	#[test]
	fn a_barricaded_perma_locked_or_broken_window_gives_nothing_for_a_tap() {
		let tap = Held {
			seconds: 0.1,
		};
		let barricaded = WindowState {
			barricade: Some(pz_world::Barricade::empty()),
			..WindowState::default()
		};
		let perma = WindowState {
			permanently_locked: true,
			..WindowState::default()
		};
		let smashed = WindowState {
			smashed: true,
			..WindowState::default()
		};
		for state in [barricaded, perma, smashed] {
			assert_eq!(window_context(&state, tap), None);
		}
		let world = window_world();
		let shifted = InteractInputs {
			shift: true,
			..inputs(square(8, 5), Facing8::West, 0.1)
		};
		assert!(decide(&world, &shifted).is_none());
	}

	// spec: TV1, WI2 (measured, 28 stock trials): a hold climbs through a window whose glass is broken, whether the sash is open or shut; a tap climbs
	// through one whose glass is out and does nothing at one whose glass is left; a barricade stops both.
	#[test]
	fn a_broken_window_is_climbed_through_by_a_hold_and_one_with_its_glass_out_by_a_tap_too() {
		let (tap, hold) = (
			Held {
				seconds: 0.1,
			},
			Held {
				seconds: 0.6,
			},
		);
		for open in [false, true] {
			let smashed = WindowState {
				open,
				smashed: true,
				..WindowState::default()
			};
			assert_eq!(window_context(&smashed, hold), Some(WindowContext::ClimbThrough));
			assert_eq!(window_context(&smashed, tap), None);
			let glass_out = WindowState {
				glass_removed: true,
				..smashed
			};
			assert_eq!(window_context(&glass_out, tap), Some(WindowContext::ClimbThrough));
			assert_eq!(window_context(&glass_out, hold), Some(WindowContext::ClimbThrough));
			let barred = WindowState {
				barricade: Some(pz_world::Barricade::empty()),
				..glass_out
			};
			assert_eq!(window_context(&barred, hold), None);
		}
	}

	// spec: WI2: a locked window is opened by the key (a struggle outdoors), so the lock plays no part in the decision; an open window is shut by a tap and
	// climbed through by a hold; a barricade stops both.
	#[test]
	fn an_open_window_is_shut_by_a_tap_and_climbed_by_a_hold() {
		let locked = WindowState {
			locked: true,
			..WindowState::default()
		};
		assert_eq!(
			window_context(
				&locked,
				Held {
					seconds: 0.1
				}
			),
			Some(WindowContext::Open)
		);
		let open = WindowState {
			open: true,
			..WindowState::default()
		};
		assert_eq!(
			window_context(
				&open,
				Held {
					seconds: 0.1
				}
			),
			Some(WindowContext::Close)
		);
		assert_eq!(
			window_context(
				&open,
				Held {
					seconds: 0.6
				}
			),
			Some(WindowContext::ClimbThrough)
		);
		let barred_open = WindowState {
			barricade: Some(pz_world::Barricade::empty()),
			..open
		};
		assert_eq!(
			window_context(
				&barred_open,
				Held {
					seconds: 0.1
				}
			),
			None
		);
	}
}
