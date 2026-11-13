//! The squares the cut-away rules work on for one picture: facts of the squares round the player on the levels -1 to 4, with
//! what the player could see and can see of them (spec `spec/render/cutaway.md` C1 to C7, `vision.md`).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use super::RenderWorld;
use super::cutaway::{HIGHEST_LEVEL, LOWEST_LEVEL, LockedSight, Player, SquareMap};

use super::peek_edges::open_sides_of;
use super::player_sight::{PlayerSight, player_sight};
use super::vision::Viewpoint;

/// The area is grown by this many squares on each side so the squares behind a wall (3 squares north-west, C2) are known.
const MARGIN_SQUARES: i32 = 4;

/// A rectangle of squares: x and y from `low` up to but not including `high`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Area {
	pub low: (i32, i32),
	pub high: (i32, i32),
}

impl Area {
	/// The area the cut-away rules read for a picture over `window`: grown by the margin that makes the squares behind a wall known.
	pub fn read_for_cutaway(self) -> Area {
		self.grown(MARGIN_SQUARES)
	}

	/// Whether every square of `other` lies inside this area.
	pub fn contains(
		self,
		other: Area,
	) -> bool {
		self.low.0 <= other.low.0
			&& self.low.1 <= other.low.1
			&& self.high.0 >= other.high.0
			&& self.high.1 >= other.high.1
	}

	/// The smallest area that holds both.
	pub fn covering(
		self,
		other: Area,
	) -> Area {
		Area {
			low: (self.low.0.min(other.low.0), self.low.1.min(other.low.1)),
			high: (self.high.0.max(other.high.0), self.high.1.max(other.high.1)),
		}
	}

	pub fn grown(
		self,
		by: i32,
	) -> Area {
		Area {
			low: (self.low.0 - by, self.low.1 - by),
			high: (self.high.0 + by, self.high.1 + by),
		}
	}
}

/// Where the player's sight comes from: the vision rules, or the flags another source (a recorded game) says.
pub trait SightSource {
	/// (could see, can see) for a square. `sight` holds what the vision rules found for the player's level.
	fn sight_of(
		&self,
		view: &Viewpoint,
		sight: &PlayerSight,
		place: (i32, i32, i32),
	) -> (bool, bool);

	/// Whether the flags are exactly the vision rules' own, so that a world which keeps its squares may work them out when asked
	/// instead of for every square.
	fn is_modelled(&self) -> bool {
		false
	}
}

/// The flags `pz-vision` works out (spec `vision.md` V5 to V7).
pub struct ModelledSight;

impl SightSource for ModelledSight {
	fn sight_of(
		&self,
		_view: &Viewpoint,
		sight: &PlayerSight,
		place: (i32, i32, i32),
	) -> (bool, bool) {
		could_and_can_see(sight, place)
	}

	fn is_modelled(&self) -> bool {
		true
	}
}

/// The vision rules' flags of one square: only the player's level has any.
fn could_and_can_see(
	sight: &PlayerSight,
	(x, y, z): (i32, i32, i32),
) -> (bool, bool) {
	(sight.could_see(x, y, z), sight.can_see(x, y, z))
}

/// Flags given square by square (a recorded game's listing); a square not in it is neither.
pub struct GivenSight(pub HashMap<(i32, i32, i32), (bool, bool)>);

impl SightSource for GivenSight {
	fn sight_of(
		&self,
		_view: &Viewpoint,
		_sight: &PlayerSight,
		place: (i32, i32, i32),
	) -> (bool, bool) {
		self.0.get(&place).copied().unwrap_or((false, false))
	}
}

/// Could-see from the vision rules and can-see from a recorded game: the squares in the set are the ones the game could see and
/// was looking at. The cone of the field of view depends on the light of the player's room (vision.md V16), which the renderer does not
/// work out yet; this keeps the rest of the cut-away rules checkable until it does.
pub struct ModelledSightWithGivenCanSee(pub HashSet<(i32, i32, i32)>);

impl SightSource for ModelledSightWithGivenCanSee {
	fn sight_of(
		&self,
		view: &Viewpoint,
		sight: &PlayerSight,
		place: (i32, i32, i32),
	) -> (bool, bool) {
		let (could, _) = could_and_can_see(sight, place);
		let own_square = (view.x.floor() as i32, view.y.floor() as i32, view.level) == place;
		(could, could && (own_square || self.0.contains(&place)))
	}
}

/// The squares of an area on the levels -1 to 4 with the facts the rules need.
///
/// The map is the chunks that cover the area (kept from picture to picture when the world keeps its squares), cut off at the area's
/// edge: the wall runs and the test that a wall belongs to no building see only the squares inside it. A world that keeps its squares
/// gives the map sight that is worked out for the squares the rules ask about; any other world, or a source that is not the vision
/// rules' own, gives it the flags of every square.
pub fn build_square_map(
	world: &RenderWorld<'_>,
	area: Area,
	player: &Player,
	sight_source: &dyn SightSource,
) -> SquareMap {
	let area = area.grown(MARGIN_SQUARES);
	let sight = player_sight(world, area, player);
	let rectangle = (area.low, area.high);
	let (first, (wide, high)) = SquareMap::chunks_covering(rectangle);
	let chunks: Vec<_> = (first.1..first.1 + high)
		.flat_map(|chunk_y| (first.0..first.0 + wide).map(move |chunk_x| (chunk_x, chunk_y)))
		.map(|chunk| world.chunk_facts(chunk))
		.collect();
	let open_sides = open_sides_of(world, player);
	if sight_source.is_modelled() && sight.is_on_demand() {
		let mut map = SquareMap::over_chunks(
			rectangle,
			first,
			wide,
			chunks,
			Arc::new(LockedSight::new(sight)),
		);
		map.set_open_sides(open_sides);
		return map;
	}
	let view = Viewpoint {
		x: player.x,
		y: player.y,
		level: player.level,
		facing: player.facing,
	};
	let mut map = SquareMap::over_chunks_with_listed_sight(rectangle, first, wide, chunks);
	map.set_open_sides(open_sides);
	for z in LOWEST_LEVEL..=HIGHEST_LEVEL {
		let places: Vec<_> = map.places_on(z).collect();
		for place in places {
			let (could_see, can_see) = sight_source.sight_of(&view, &sight, place);
			map.list_sight(place, could_see, can_see);
		}
	}
	map
}
