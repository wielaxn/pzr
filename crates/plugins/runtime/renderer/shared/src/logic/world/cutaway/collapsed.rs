//! Buildings in front of the player collapse: their walls are cut all round (cutaway.md C6, C7).

use std::collections::BTreeSet;

use super::fences::points_of_interest;
use super::flags::CutFlags;
use super::runs::{Direction, runs_on_level};
use super::squares::{BuildingRect, SquareMap};
use super::{Half, Player};

/// C6: the highest level the screen lines are followed up to.
const TOP_LEVEL: i32 = 2;
/// C6: squares along the diagonal that are looked at from a square (the "all" set).
const DIAGONAL_STEPS: i32 = 4;
/// C6: the extra squares of the "side" set, for the left half and for the right half.
const LEFT_SIDE: [(i32, i32); 3] = [(0, 1), (1, 2), (2, 3)];
const RIGHT_SIDE: [(i32, i32); 3] = [(1, 0), (2, 1), (3, 2)];
/// C7: a collapsed building's walls are cut inside its rectangle grown by this many squares on every side.
const CUT_MARGIN: i32 = 1;

type Buildings = BTreeSet<BuildingRect>;

/// C6: the buildings that have a square on the screen line above (x, y, z): the square (x + 3 j, y + 3 j) of level z + j for
/// each j, or any square under it on a lower level.
fn buildings_on_screen_line(
	map: &SquareMap,
	x: i32,
	y: i32,
	z: i32,
) -> Buildings {
	let mut found = Buildings::new();
	for j in 0..=(TOP_LEVEL - z) {
		let (xx, yy, zz) = (x + 3 * j, y + 3 * j, z + j);
		if !map.contains(xx, yy, zz) {
			continue;
		}
		let mut building = map.building_of(xx, yy, zz);
		if let Some(b) = building {
			found.insert(b);
		}
		for below in (0..zz).rev() {
			if building.is_some() {
				break;
			}
			building = map.building_of(xx, yy, below);
			if let Some(b) = building {
				found.insert(b);
			}
		}
	}
	found
}

/// C6: the buildings that may hide the square (x, y, z) for a viewer in its left or right half.
fn occluders(
	map: &SquareMap,
	x: i32,
	y: i32,
	z: i32,
	half: Half,
) -> Buildings {
	let mut found = Buildings::new();
	for k in 0..DIAGONAL_STEPS {
		found.extend(buildings_on_screen_line(map, x + k, y + k, z));
	}
	let side = match half {
		Half::Left => &LEFT_SIDE,
		Half::Right => &RIGHT_SIDE,
	};
	for (dx, dy) in side {
		found.extend(buildings_on_screen_line(map, x + dx, y + dy, z));
	}
	found
}

/// C6: the buildings in front of a square, looked at from one half.
fn in_front_of(
	map: &SquareMap,
	x: i32,
	y: i32,
	z: i32,
	half: Half,
) -> Buildings {
	let mut found = occluders(map, x, y, z, half);
	let other = half.other();
	let upper_squares: [(i32, i32, Half); 4] = match half {
		Half::Left => [(2, 2, half), (1, 1, half), (2, 3, other), (1, 2, other)],
		Half::Right => [(2, 2, half), (1, 1, half), (3, 2, other), (2, 1, other)],
	};
	for (dx, dy, upper_half) in upper_squares {
		let near = (x + dx, y + dy, z + 1);
		if map.contains(near.0, near.1, near.2) {
			found.extend(occluders(map, near.0, near.1, near.2, upper_half));
		} else if map.contains(near.0 + 3, near.1 + 3, near.2 + 1) {
			found.extend(occluders(map, near.0 + 3, near.1 + 3, near.2 + 1, upper_half));
		}
	}
	found
}

/// C6: the collapsed buildings: for the player's square and each point of interest the buildings of the left list, and only
/// when it is empty those of the right list.
pub fn collapsed_buildings(
	map: &SquareMap,
	player: &Player,
) -> Buildings {
	let mut collapsed = Buildings::new();
	for (x, y) in points_of_interest(map, player) {
		let mut found = in_front_of(map, x, y, player.level, Half::Left);
		if found.is_empty() {
			found = in_front_of(map, x, y, player.level, Half::Right);
		}
		collapsed.extend(found);
	}
	collapsed
}

/// C7: every wall of a collapsed building is cut.
pub fn collapsed_wall_flags(
	map: &SquareMap,
	player: &Player,
	collapsed: &Buildings,
) -> CutFlags {
	let mut flags = CutFlags::default();
	for direction in Direction::BOTH {
		for run in runs_on_level(map, player.level, direction) {
			for &building in collapsed {
				let (bx, by, bw, bh) = building;
				let along_line = match direction {
					Direction::North => (by, bh),
					Direction::West => (bx, bw),
				};
				if run.line < along_line.0 || run.line > along_line.0 + along_line.1 {
					continue;
				}
				let touches = run.places().any(|place| {
					let beyond = run.beyond(place);
					map.building_of(place.0, place.1, place.2) == Some(building)
						|| map.building_of(beyond.0, beyond.1, beyond.2) == Some(building)
				});
				if !touches {
					continue;
				}
				for place in run.places() {
					let inside = place.0 >= bx - CUT_MARGIN
						&& place.0 < bx - CUT_MARGIN + bw + 2 * CUT_MARGIN
						&& place.1 >= by - CUT_MARGIN
						&& place.1 < by - CUT_MARGIN + bh + 2 * CUT_MARGIN;
					let Some(square) = map.get(place.0, place.1, place.2) else {
						continue;
					};
					if inside && square.has_objects() {
						flags.add(place, direction.flag());
						if square.walls.corner_post {
							flags.add(place, Direction::North.flag() | Direction::West.flag());
						}
					}
				}
			}
		}
	}
	flags
}
