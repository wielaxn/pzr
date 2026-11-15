//! The cut-away walls of one picture: which squares are cut and how (spec `spec/render/cutaway.md`).

use std::sync::Arc;

use super::region::tiles_in_window;
use crate::projection::{Camera, LEVEL_HEIGHT_UNITS, TILE_HEIGHT_UNITS, TILE_WIDTH_UNITS};
use crate::rules::RenderRules;
use crate::scene::{PlayerMode, Shot};
use crate::world::Area;
use crate::world::cutaway::{BuildingRect, CutFlags, CutSelection, Player, SquareMap, select_cuts};

/// C4b: only the chunks whose picture reaches the window get flags. A chunk's box runs from the leftmost to the rightmost corner of its
/// floor diamond widened by this many units, and from this far above its highest corner to this far below its lowest.
const CHUNK_BOX_SIDE_UNITS: f64 = 32.0;
const CHUNK_BOX_ABOVE_UNITS: f64 = 320.0;
const CHUNK_BOX_BELOW_UNITS: f64 = 64.0;
pub(super) const CHUNK_SQUARES: i32 = 8;

/// The cut flags the picture is drawn with.
#[derive(Debug, Clone, Default)]
pub struct CutawayPlan {
	/// The level the picture's player stands on: the camera's level.
	pub level: i32,
	/// Q226: the roof pieces of the tile types `WestRoofB`, `M` and `T` fade beside a collapsed building by the tile-type rule. Off: the
	/// gutters and eaves of the `roofs_accents_` sheets fade within two squares of it, on any level (the picture of the `clean` profile).
	pub roof_overhangs_by_tile_type: bool,
	pub flags: CutFlags,
	/// The squares the rules worked on, with what the player could see and can see of them.
	pub squares: Arc<SquareMap>,
	/// The buildings that are collapsed: no upper floors, overhanging roof pieces beside them faded (C15, CO-L5).
	pub collapsed: Vec<BuildingRect>,
}

/// The player of a shot.
pub fn player_of(shot: &Shot) -> Player {
	let (x, y) = shot.settings.player_position();
	Player {
		x,
		y,
		level: shot.settings.z,
		facing: shot.settings.facing,
		flagged: shot.settings.flagged,
	}
}

/// C1 to C7 for the picture's player; a view with no character, under the rule of Q182, has nothing cut and nothing collapsed.
pub fn selection_for(
	shot: &Shot,
	rules: &RenderRules,
	map: &SquareMap,
	player: &Player,
) -> CutSelection {
	let nobody_stands_there = shot.settings.player == PlayerMode::Absent;
	// pzr:fix Q182 a free camera with no character cuts no wall and collapses no building, so no roof or wall is drawn cut for nobody
	if nobody_stands_there && rules.free_camera_shows_whole_buildings {
		return CutSelection::default();
	}
	select_cuts(map, player)
}

/// The squares that can show in the window, as a rectangle on the player's level (all levels use it).
pub fn area_of_window(
	camera: &Camera,
	level: i32,
) -> Area {
	let tiles = tiles_in_window(camera, level);
	let (mut low, mut high) = ((i32::MAX, i32::MAX), (i32::MIN, i32::MIN));
	for (x, y, _) in tiles {
		low = (low.0.min(x), low.1.min(y));
		high = (high.0.max(x + 1), high.1.max(y + 1));
	}
	Area {
		low: (
			low.0.div_euclid(CHUNK_SQUARES) * CHUNK_SQUARES,
			low.1.div_euclid(CHUNK_SQUARES) * CHUNK_SQUARES,
		),
		high: (high.0, high.1),
	}
}

/// C4b: whether the picture of a chunk of level `level` reaches the window.
fn chunk_reaches_window(
	chunk: (i32, i32),
	level: i32,
	camera: &Camera,
) -> bool {
	let (x0, y0) = (chunk.0 * CHUNK_SQUARES, chunk.1 * CHUNK_SQUARES);
	let corners = [(0, 0), (CHUNK_SQUARES, 0), (0, CHUNK_SQUARES), (CHUNK_SQUARES, CHUNK_SQUARES)];
	let points = corners.map(|(dx, dy)| {
		let across =
			TILE_WIDTH_UNITS / 2.0 * f64::from(x0 + dx - (y0 + dy)) - camera.offset_x as f64;
		let down = TILE_HEIGHT_UNITS / 2.0 * f64::from(x0 + dx + y0 + dy)
			- LEVEL_HEIGHT_UNITS * f64::from(level)
			- camera.offset_y as f64;
		(across, down)
	});
	let (left, right) = bounds(points.map(|p| p.0));
	let (top, bottom) = bounds(points.map(|p| p.1));
	let window = (f64::from(camera.width) * camera.zoom, f64::from(camera.height) * camera.zoom);
	right + CHUNK_BOX_SIDE_UNITS > 0.0
		&& left - CHUNK_BOX_SIDE_UNITS < window.0
		&& bottom + CHUNK_BOX_BELOW_UNITS > 0.0
		&& top - CHUNK_BOX_ABOVE_UNITS < window.1
}

fn bounds(values: [f64; 4]) -> (f64, f64) {
	values.iter().fold((f64::MAX, f64::MIN), |(low, high), &v| (low.min(v), high.max(v)))
}

/// C4b: the cut flags of the chunks whose picture reaches the window; the others get none.
pub fn keep_cuts_in_reach(
	flags: &CutFlags,
	camera: &Camera,
) -> CutFlags {
	let mut kept = flags.clone();
	kept.retain(|(x, y, z)| {
		chunk_reaches_window((x.div_euclid(CHUNK_SQUARES), y.div_euclid(CHUNK_SQUARES)), z, camera)
	});
	kept
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::projection::FollowedPosition;
	use crate::scene::Facing;
	use crate::view::{Lighting, NO_CHARACTER, ViewDescription};
	use crate::world::cutaway::{SquareFacts, WallPieces};

	const ROOM_ID: i64 = 7;
	/// A room of 4 by 4 squares at (10, 10) with the north wall of the row y = 14 south of it: the wall a player in the room has cut.
	fn room_with_a_south_wall() -> SquareMap {
		let mut map = SquareMap::new();
		for x in 8..16 {
			for y in 6..16 {
				let in_room = (10..14).contains(&x) && (10..14).contains(&y);
				let facts = SquareFacts {
					object_count: 1,
					room: in_room.then_some(ROOM_ID),
					building: in_room.then_some((10, 10, 4, 4)),
					walls: WallPieces {
						north_wall_like: y == 14,
						..WallPieces::default()
					},
					..SquareFacts::default()
				};
				map.insert_with_sight((x, y, 0), facts, (true, true));
			}
		}
		map
	}

	fn view_of(player: u8) -> ViewDescription {
		ViewDescription {
			player,
			camera: FollowedPosition {
				x: 11.5,
				y: 11.5,
				level: 0.0,
			},
			facing: Facing::South,
			zoom: 1.0,
			target_size: (1280, 720),
			lighting: Lighting::Off,
			character_place: None,
			pose_serial: 0,
			flagged: None,
		}
	}

	fn selection(
		view: &ViewDescription,
		free_camera_shows_whole_buildings: bool,
	) -> CutSelection {
		let shot = Shot::for_view(view);
		let rules = RenderRules {
			free_camera_shows_whole_buildings,
			..RenderRules::FAITHFUL
		};
		selection_for(&shot, &rules, &room_with_a_south_wall(), &player_of(&shot))
	}

	#[test]
	fn a_character_in_a_room_has_the_wall_in_front_of_it_cut() {
		let selection = selection(&view_of(0), true);
		assert_eq!(selection.flags.of(11, 14, 0), 1);
		assert!(!selection.collapsed.is_empty());
	}

	#[test]
	fn a_free_camera_cuts_nothing_when_the_rule_is_on() {
		let selection = selection(&view_of(NO_CHARACTER), true);
		assert_eq!(selection.flags.of(11, 14, 0), 0);
		assert!(selection.collapsed.is_empty());
	}

	#[test]
	fn a_free_camera_stands_in_for_a_player_when_the_rule_is_off() {
		let selection = selection(&view_of(NO_CHARACTER), false);
		assert_eq!(selection.flags.of(11, 14, 0), 1);
	}
}
