//! Fences and free walls, and the points of interest the player's view gives the rules (cutaway.md C5).

use super::Player;
use super::flags::CutFlags;
use super::runs::{Direction, Run, runs_on_level};
use super::squares::{BuildingRect, SquareMap};

/// C5: how far south (or east) of a run the player's own square and the other points of interest cut a fence.
const FENCE_REACH_OF_PLAYER: i32 = 6;
const FENCE_REACH_OF_OTHER_POINTS: i32 = 3;
/// C5: the block of squares examined round the player starts this many squares before his position and is this wide.
const BAND_START_BEFORE_PLAYER: f64 = 4.0;
const BAND_WIDTH: i32 = 10;
/// C5: the band keeps the squares whose offset from the player has |dy - dx| below this.
const BAND_HALF_WIDTH: f64 = 4.5;

/// C5, C6: the squares the rules look from: the player's own, then the squares of a band south-east of him that could be
/// seen and lie outside every building or in his building.
pub fn points_of_interest(
	map: &SquareMap,
	player: &Player,
) -> Vec<(i32, i32)> {
	let own = player.square();
	let own_building = map.building_of(own.0, own.1, own.2);
	let mut points = vec![(own.0, own.1)];
	let (start_x, start_y) = (
		(player.x - BAND_START_BEFORE_PLAYER).floor() as i32,
		(player.y - BAND_START_BEFORE_PLAYER).floor() as i32,
	);
	for y in start_y..start_y + BAND_WIDTH {
		for x in start_x..start_x + BAND_WIDTH {
			if (x, y) == (own.0, own.1) || !is_south_east_of_player(player, x, y) {
				continue;
			}
			if is_in_band(player, x, y)
				&& is_visible_outsider_or_housemate(map, player.level, x, y, own_building)
			{
				points.push((x, y));
			}
		}
	}
	points
}

/// The square's x is not before the player's square and its y is not before the player's, in at least one of the two.
fn is_south_east_of_player(
	player: &Player,
	x: i32,
	y: i32,
) -> bool {
	x >= player.x.floor() as i32 || y >= player.y.floor() as i32
}

fn is_in_band(
	player: &Player,
	x: i32,
	y: i32,
) -> bool {
	let (dx, dy) = (f64::from(x) - player.x, f64::from(y) - player.y);
	dy < dx + BAND_HALF_WIDTH && dy > dx - BAND_HALF_WIDTH
}

fn is_visible_outsider_or_housemate(
	map: &SquareMap,
	level: i32,
	x: i32,
	y: i32,
	own_building: Option<BuildingRect>,
) -> bool {
	map.get(x, y, level).is_some_and(|s| s.building.is_none() || s.building == own_building)
		&& map.could_see(x, y, level)
}

/// C5: neither the squares of the run nor the squares beyond them belong to a building.
fn belongs_to_no_building(
	map: &SquareMap,
	run: &Run,
) -> bool {
	run.places().all(|place| {
		let Some(square) = map.get(place.0, place.1, place.2) else {
			return false;
		};
		let beyond = run.beyond(place);
		square.building.is_none() && map.building_of(beyond.0, beyond.1, beyond.2).is_none()
	})
}

/// Whether a point of interest that the player can see lies 1 to `reach` squares before the run (north of a north run,
/// west of a west run).
fn point_cuts_run(
	map: &SquareMap,
	run: &Run,
	point: (i32, i32),
	reach: i32,
) -> bool {
	if !map.can_see(point.0, point.1, run.level) {
		return false;
	}
	let (along_line, run_line) = match run.direction {
		Direction::North => (point.1, run.line),
		Direction::West => (point.0, run.line),
	};
	along_line < run_line && along_line >= run_line - reach
}

/// C5: the flags of fences and free walls.
pub fn fence_flags(
	map: &SquareMap,
	player: &Player,
) -> CutFlags {
	let points = points_of_interest(map, player);
	let mut flags = CutFlags::default();
	for direction in Direction::BOTH {
		for run in runs_on_level(map, player.level, direction) {
			if !belongs_to_no_building(map, &run) {
				continue;
			}
			let cut = points.iter().enumerate().any(|(i, &point)| {
				let reach = if i == 0 {
					FENCE_REACH_OF_PLAYER
				} else {
					FENCE_REACH_OF_OTHER_POINTS
				};
				point_cuts_run(map, &run, point, reach)
			});
			if cut {
				for place in run.places().filter(|p| map.contains(p.0, p.1, p.2)) {
					flags.add(place, direction.flag());
				}
			}
		}
	}
	flags
}
