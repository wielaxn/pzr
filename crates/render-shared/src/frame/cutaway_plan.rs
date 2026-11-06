//! The cut-away walls of one picture: which squares are cut and how (spec `spec/render/cutaway.md`).

use super::region::tiles_in_window;
use crate::projection::{Camera, LEVEL_HEIGHT_UNITS, TILE_HEIGHT_UNITS, TILE_WIDTH_UNITS};
use crate::scene::Shot;
use crate::world::RenderWorld;
use crate::world::cutaway::{BuildingRect, CutFlags, CutSelection, Player, SquareMap, select_cuts};
use crate::world::{Area, SightSource, build_square_map};

/// C4b: only the chunks whose picture reaches the window get flags. A chunk's box runs from the leftmost to the rightmost corner of its
/// floor diamond widened by this many units, and from this far above its highest corner to this far below its lowest.
const CHUNK_BOX_SIDE_UNITS: f64 = 32.0;
const CHUNK_BOX_ABOVE_UNITS: f64 = 320.0;
const CHUNK_BOX_BELOW_UNITS: f64 = 64.0;
pub(super) const CHUNK_SQUARES: i32 = 8;

/// The cut flags the picture is drawn with.
#[derive(Debug, Clone, Default)]
pub struct CutawayPlan {
	pub flags: CutFlags,
	/// The squares the rules worked on, with what the player could see and can see of them.
	pub squares: SquareMap,
	/// The buildings that are collapsed: no upper floors, roof edges faded (C15).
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
	}
}

/// The squares that can show in the window, as a rectangle on the player's level (all levels use it).
pub(super) fn area_of_window(camera: &Camera, level: i32) -> Area {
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
fn chunk_reaches_window(chunk: (i32, i32), level: i32, camera: &Camera) -> bool {
	let (x0, y0) = (chunk.0 * CHUNK_SQUARES, chunk.1 * CHUNK_SQUARES);
	let corners = [
		(0, 0),
		(CHUNK_SQUARES, 0),
		(0, CHUNK_SQUARES),
		(CHUNK_SQUARES, CHUNK_SQUARES),
	];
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
	let window = (
		f64::from(camera.width) * camera.zoom,
		f64::from(camera.height) * camera.zoom,
	);
	right + CHUNK_BOX_SIDE_UNITS > 0.0
		&& left - CHUNK_BOX_SIDE_UNITS < window.0
		&& bottom + CHUNK_BOX_BELOW_UNITS > 0.0
		&& top - CHUNK_BOX_ABOVE_UNITS < window.1
}

fn bounds(values: [f64; 4]) -> (f64, f64) {
	values.iter().fold((f64::MAX, f64::MIN), |(low, high), &v| {
		(low.min(v), high.max(v))
	})
}

/// Works out the cut flags for the picture of a shot.
pub fn plan_cutaway(
	shot: &Shot,
	camera: &Camera,
	world: &RenderWorld<'_>,
	sight: &dyn SightSource,
) -> CutawayPlan {
	let player = player_of(shot);
	let area = area_of_window(camera, player.level);
	let map = build_square_map(world, area, &player, sight);
	let CutSelection {
		mut flags,
		collapsed,
	} = select_cuts(&map, &player);
	flags.retain(|(x, y, z)| {
		chunk_reaches_window(
			(x.div_euclid(CHUNK_SQUARES), y.div_euclid(CHUNK_SQUARES)),
			z,
			camera,
		)
	});
	CutawayPlan {
		flags,
		squares: map,
		collapsed,
	}
}
