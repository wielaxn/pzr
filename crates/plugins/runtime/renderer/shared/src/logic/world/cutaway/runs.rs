//! Wall runs: the maximal rows (north walls) and columns (west walls) of wall-like squares inside one chunk (cutaway.md Terms,
//! C2).

use super::squares::{Place, RoomKey, SquareMap};

/// The chunk edge in squares.
pub const CHUNK_SQUARES: i32 = 8;

/// The squares behind a north wall whose rooms the wall's picture covers (C2), as offsets from a square of the run.
pub const NORTH_OCCLUDED: [(i32, i32); 6] =
	[(-1, -1), (-2, -2), (-3, -3), (0, -1), (-1, -2), (-2, -3)];
/// The same for a west wall.
pub const WEST_OCCLUDED: [(i32, i32); 6] =
	[(-1, -1), (-2, -2), (-3, -3), (-1, 0), (-2, -1), (-3, -2)];

/// Which of the two wall directions a run has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
	North,
	West,
}

impl Direction {
	/// The cut-flag bit of the direction: 1 north, 2 west.
	pub fn flag(self) -> u8 {
		match self {
			Direction::North => 1,
			Direction::West => 2,
		}
	}

	pub fn occluded_offsets(self) -> &'static [(i32, i32); 6] {
		match self {
			Direction::North => &NORTH_OCCLUDED,
			Direction::West => &WEST_OCCLUDED,
		}
	}

	pub const BOTH: [Direction; 2] = [Direction::North, Direction::West];
}

/// A run of wall-like squares on one line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
	pub direction: Direction,
	pub level: i32,
	/// A north run: its row (y) and the columns from `from` up to but not including `to`; a west run the same with
	/// the column and the rows.
	pub line: i32,
	pub from: i32,
	pub to: i32,
}

impl Run {
	/// The squares of the run.
	pub fn places(&self) -> impl Iterator<Item = Place> + '_ {
		(self.from..self.to).map(move |along| self.place_at(along))
	}

	fn place_at(
		&self,
		along: i32,
	) -> Place {
		match self.direction {
			Direction::North => (along, self.line, self.level),
			Direction::West => (self.line, along, self.level),
		}
	}

	/// The square beyond a square of the run (north of a north wall, west of a west wall).
	pub fn beyond(
		&self,
		place: Place,
	) -> Place {
		match self.direction {
			Direction::North => (place.0, place.1 - 1, place.2),
			Direction::West => (place.0 - 1, place.1, place.2),
		}
	}
}

/// C2: the rooms the run's wall picture covers.
pub fn occluded_rooms(
	map: &SquareMap,
	run: &Run,
) -> Vec<RoomKey> {
	let mut rooms = Vec::new();
	for (x, y, z) in run.places() {
		for (dx, dy) in run.direction.occluded_offsets() {
			if let Some(room) = map.cutaway_room_of(x + dx, y + dy, z)
				&& !rooms.contains(&room)
			{
				rooms.push(room);
			}
		}
	}
	rooms
}

/// All runs of one direction on one level: maximal stretches of wall-like squares along one line within one chunk.
pub fn runs_on_level(
	map: &SquareMap,
	level: i32,
	direction: Direction,
) -> Vec<Run> {
	let mut wall_like: Vec<(i32, i32)> = map
		.places_on(level)
		.filter_map(|(x, y, z)| {
			let walls = map.get(x, y, z)?.walls;
			match direction {
				Direction::North => walls.north_wall_like.then_some((y, x)),
				Direction::West => walls.west_wall_like.then_some((x, y)),
			}
		})
		.collect();
	wall_like.sort_unstable_by_key(|&(line, along)| (line, along.div_euclid(CHUNK_SQUARES), along));
	let mut runs: Vec<Run> = Vec::new();
	for (line, along) in wall_like {
		let continues = runs.last().is_some_and(|run| {
			run.line == line
				&& run.to == along
				&& (run.to - 1).div_euclid(CHUNK_SQUARES) == along.div_euclid(CHUNK_SQUARES)
		});
		if continues {
			runs.last_mut().expect("a run to continue").to = along + 1;
		} else {
			runs.push(Run {
				direction,
				level,
				line,
				from: along,
				to: along + 1,
			});
		}
	}
	runs
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::world::cutaway::squares::{SquareFacts, WallPieces};

	fn wall_square(
		north: bool,
		west: bool,
	) -> SquareFacts {
		SquareFacts {
			object_count: 1,
			walls: WallPieces {
				north_wall_like: north,
				west_wall_like: west,
				corner_post: false,
			},
			..SquareFacts::default()
		}
	}

	#[test]
	fn a_run_stops_at_a_gap_and_at_the_chunk_edge() {
		let mut map = SquareMap::new();
		for x in [5, 6, 7, 8, 9, 11] {
			map.insert((x, 20, 0), wall_square(true, false));
		}
		let mut runs = runs_on_level(&map, 0, Direction::North);
		runs.sort_by_key(|r| r.from);
		let spans: Vec<(i32, i32)> = runs.iter().map(|r| (r.from, r.to)).collect();
		assert_eq!(spans, [(5, 8), (8, 10), (11, 12)]);
	}

	#[test]
	fn a_west_run_is_a_column() {
		let mut map = SquareMap::new();
		for y in [3, 4, 5] {
			map.insert((10, y, 0), wall_square(false, true));
		}
		let runs = runs_on_level(&map, 0, Direction::West);
		assert_eq!(runs.len(), 1);
		let places: Vec<Place> = runs[0].places().collect();
		assert_eq!(places, [(10, 3, 0), (10, 4, 0), (10, 5, 0)]);
		assert_eq!(runs[0].beyond((10, 4, 0)), (9, 4, 0));
	}
}
