//! The objects of the map whose picture draws the pixel under a screen point, best first (spec: sim/world-interaction.md WI31, WI32).

use pz_world::{ObjectKind, SquarePos, WorldView};

use super::scores::{PickFacts, score_of};
use crate::support::host::Host;
use crate::support::map_squares::position_of;
use crate::support::target::Square;
use crate::support::world_view::WorldView as CameraView;

/// Render S1: the frame of a sprite is placed this far left of its tile's north corner and this far above it.
const FRAME_LEFT_UNITS: f32 = 64.0;
const FRAME_TOP_UNITS: f32 = 192.0;
/// The squares to look in round the ground point under the pointer, as steps in x and in y. A picture is 128 units wide, so it reaches one tile
/// across the screen (the steps differ by at most 2 in x and y), and 256 units tall, so it stands up to 4 squares nearer the bottom of the screen.
const STEPS: std::ops::RangeInclusive<i32> = -3..=6;
const MOST_ACROSS: i32 = 2;
const NEAREST_BEHIND: i32 = -2;
const FARTHEST_BEHIND: i32 = 8;

/// An object of the map the pointer lies on, with the score that ranks it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
	pub square: Square,
	pub index: usize,
	pub kind: ObjectKind,
	pub sprite: String,
	pub score: i32,
}

/// The objects under the screen point on the player's floor, the best first: the highest score wins, and of equal scores the object later in its square's
/// list. `player` is the square the player stands on and its place.
pub fn candidates_at(
	host: &Host,
	view: &CameraView,
	point: (f32, f32),
	player: (SquarePos, [f64; 3]),
) -> Vec<Candidate> {
	let Some(terrain) = host.terrain() else {
		return Vec::new();
	};
	let Some(install) = host.client().install.borrow().clone() else {
		return Vec::new();
	};
	let level = player.0.z;
	let (ground_x, ground_y) = view.ground_under(point, view.level);
	let (base_x, base_y) = (ground_x.floor() as i32, ground_y.floor() as i32);
	let mut found: Vec<(Candidate, usize)> = Vec::new();
	let world = terrain.read();
	for step_x in STEPS {
		for step_y in STEPS {
			if (step_x - step_y).abs() > MOST_ACROSS || !(NEAREST_BEHIND..=FARTHEST_BEHIND).contains(&(step_x + step_y)) {
				continue;
			}
			let at = SquarePos::new(base_x + step_x, base_y + step_y, level);
			let Some(square) = world.square(at) else {
				continue;
			};
			for (index, object) in square.objects().enumerate() {
				if object.kind() == ObjectKind::WorldItem {
					continue;
				}
				let on = Square {
					x: at.x,
					y: at.y,
					z: at.z,
				};
				// The name comes from the guard held here: asking `shown_sprite_name` would take the terrain's read lock a second time, and a second
				// read waits behind a writer that is already queued (the scene thread loading chunks), which froze the main thread for good.
				let name = world.tiles().name(object.sprite()).to_owned();
				if !draws_under(host, &install, view, point, at, &name) {
					continue;
				}
				let facts = PickFacts {
					kind: object.kind(),
					square: at,
					player: player.0,
					player_position: player.1,
					same_room: same_room(&*world, at, player.0),
				};
				let score = score_of(host, &facts, &name);
				found.push((
					Candidate {
						square: on,
						index,
						kind: object.kind(),
						sprite: name,
						score,
					},
					found.len(),
				));
			}
		}
	}
	found.sort_by_key(|(candidate, order)| std::cmp::Reverse((candidate.score, *order)));
	found.into_iter().map(|(candidate, _)| candidate).collect()
}

fn same_room(
	world: &dyn WorldView,
	object: SquarePos,
	player: SquarePos,
) -> bool {
	let room_of = |square| world.room_at(square).map(|room| room.id);
	room_of(object) == room_of(player)
}

/// Whether the point lies on a pixel the sprite draws when it stands on the tile at `at`.
fn draws_under(
	host: &Host,
	install: &std::path::Path,
	view: &CameraView,
	point: (f32, f32),
	at: SquarePos,
	name: &str,
) -> bool {
	let mut masks = host.client().picture_masks.borrow_mut();
	let Some(place) = masks.place_of(install, name) else {
		return false;
	};
	// the sprite's frame is placed in the picture's units, and the pointer is turned into the same units: a pixel of the screen is `zoom` units wide
	let corner = CameraView::units_of(at.x as f32, at.y as f32, at.z as f32);
	let left = corner.0 - FRAME_LEFT_UNITS + place.offset.0 as f32;
	let top = corner.1 - FRAME_TOP_UNITS + place.offset.1 as f32;
	let under = view.units_under(point);
	let pixel = ((under.0 - left).floor() as i32, (under.1 - top).floor() as i32);
	masks.draws(install, name, pixel)
}

/// The position of a square as the map names it.
pub fn square_position(square: Square) -> SquarePos {
	position_of(square)
}
