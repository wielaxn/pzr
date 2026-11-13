//! What the cut-away rules need to know about each square (spec `spec/render/cutaway.md` Terms, C1 to C7).

use std::sync::{Arc, Mutex};

use super::chunk_facts::ChunkFacts;
use super::peek::OpenSides;
use super::runs::CHUNK_SQUARES;
use crate::fast_hash::FastMap;

/// How many levels above and below his own the player's sight reaches (`vision.md` V35: it does not go further).
pub const LEVELS_SEEN_ACROSS: i32 = pz_vision::MOST_LEVELS_APART as i32;

/// A square's place: x, y, level.
pub type Place = (i32, i32, i32);

/// A room of the map, named by its id.
pub type RoomKey = i64;

/// A building's rectangle: x, y, width, height (the game's building definition).
pub type BuildingRect = (i32, i32, i32, i32);

/// The north and west walls a square holds, as the cut-away rules read them.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WallPieces {
	/// The square has a north wall piece that the cut can take away and is wall-like (Terms: wall-like square).
	pub north_wall_like: bool,
	pub west_wall_like: bool,
	/// The south-east corner post: cut for both directions.
	pub corner_post: bool,
}

/// C28: the room a square above level 0 has when it has none of its own, lies in a building's rectangle grown by one and has a solid
/// floor: one room for every such square of one building and level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoofRoom {
	pub room: RoomKey,
	pub building: BuildingRect,
}

impl RoofRoom {
	/// C28: the roof room of a building on a level. Its key is negative, so no room of the map has it: the map's own rooms have positive ids.
	pub fn of_building(
		building: BuildingRect,
		level: i32,
	) -> RoofRoom {
		let (x, y, _, _) = building;
		let packed = (i64::from(x) << ROOF_ROOM_KEY_X_SHIFT)
			| (i64::from(y) << ROOF_ROOM_KEY_Y_SHIFT)
			| i64::from(level);
		RoofRoom {
			room: -1 - packed,
			building,
		}
	}
}

/// How the corner of a building and a level pack into a roof room's key: 4 bits of level, 20 bits of y, the rest x.
const ROOF_ROOM_KEY_Y_SHIFT: i64 = 4;
const ROOF_ROOM_KEY_X_SHIFT: i64 = 24;

/// What the rules know about one square.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SquareFacts {
	/// The number of objects on the square (a square with none gets no cut flag).
	pub object_count: usize,
	pub room: Option<RoomKey>,
	pub building: Option<BuildingRect>,
	pub walls: WallPieces,
	pub roof_room: Option<RoofRoom>,
}

impl SquareFacts {
	pub fn has_objects(&self) -> bool {
		self.object_count > 0
	}

	/// The room the cut-away rules give the square: its own, else its roof room (C28).
	pub fn cutaway_room(&self) -> Option<RoomKey> {
		self.room.or(self.roof_room.map(|roof| roof.room))
	}

	/// The building of the room the cut-away rules give the square: the room's own, else the roof room's (C28).
	pub fn cutaway_building(&self) -> Option<BuildingRect> {
		self.building.or(self.roof_room.map(|roof| roof.building))
	}
}

/// What the player could see and can see, asked for one square at a time.
pub trait SightAnswers {
	/// Sight is not blocked between the player and the square (spec `vision.md` V5).
	fn could_see(
		&self,
		place: Place,
	) -> bool;
	/// The square is could-see and also inside the field of view (V6).
	fn can_see(
		&self,
		place: Place,
	) -> bool;
}

/// Sight that works its answers out on the first question and remembers them, made safe to share: one question at a time.
pub struct LockedSight<S>(Mutex<S>);

impl<S> LockedSight<S> {
	pub fn new(sight: S) -> LockedSight<S> {
		LockedSight(Mutex::new(sight))
	}
}

impl<S: SightAnswers> SightAnswers for LockedSight<S> {
	fn could_see(
		&self,
		place: Place,
	) -> bool {
		self.0.lock().expect("one question at a time").could_see(place)
	}

	fn can_see(
		&self,
		place: Place,
	) -> bool {
		self.0.lock().expect("one question at a time").can_see(place)
	}
}

/// Sight given square by square: a recorded game's flags, or the flags worked out for every square of the map.
#[derive(Debug, Clone, Default)]
pub struct ListedSight(FastMap<Place, (bool, bool)>);

impl ListedSight {
	pub fn set(
		&mut self,
		place: Place,
		could_see: bool,
		can_see: bool,
	) {
		self.0.insert(place, (could_see, can_see));
	}
}

impl SightAnswers for ListedSight {
	fn could_see(
		&self,
		place: Place,
	) -> bool {
		self.0.get(&place).is_some_and(|flags| flags.0)
	}

	fn can_see(
		&self,
		place: Place,
	) -> bool {
		self.0.get(&place).is_some_and(|flags| flags.1)
	}
}

/// Where a map's sight comes from.
#[derive(Clone)]
enum Sight {
	Listed(ListedSight),
	/// Worked out when a rule asks (the window's path: a few hundred squares of tens of thousands).
	OnDemand(Arc<dyn SightAnswers + Send + Sync>),
}

impl Sight {
	fn answers(&self) -> &dyn SightAnswers {
		match self {
			Sight::Listed(listed) => listed,
			Sight::OnDemand(answers) => answers.as_ref(),
		}
	}
}

/// The squares of a rectangle of the world the rules work on, by place, held as the chunks that cover it. A place outside the rectangle
/// is a square that does not exist, whatever the chunks hold: the rules (wall runs, the test that a wall belongs to no building) are
/// defined over the picture's own rectangle. A square that does not exist is never seen.
#[derive(Clone)]
pub struct SquareMap {
	bounds: Bounds,
	grid: ChunkGrid,
	sight: Sight,
	open_sides: OpenSides,
}

/// A rectangle of squares: x and y from `low` up to but not including `high`.
#[derive(Debug, Clone, Copy)]
struct Bounds {
	low: (i32, i32),
	high: (i32, i32),
}

impl Bounds {
	const EVERYWHERE: Bounds = Bounds {
		low: (i32::MIN, i32::MIN),
		high: (i32::MAX, i32::MAX),
	};

	fn contains(
		&self,
		x: i32,
		y: i32,
	) -> bool {
		(self.low.0..self.high.0).contains(&x) && (self.low.1..self.high.1).contains(&y)
	}
}

/// The chunks of a rectangle of chunks, row by row; a chunk that is not loaded is absent.
#[derive(Clone, Default)]
struct ChunkGrid {
	first: (i32, i32),
	wide: i32,
	high: i32,
	chunks: Vec<Option<Arc<ChunkFacts>>>,
}

impl ChunkGrid {
	fn index(
		&self,
		chunk: (i32, i32),
	) -> Option<usize> {
		let (column, row) = (chunk.0 - self.first.0, chunk.1 - self.first.1);
		((0..self.wide).contains(&column) && (0..self.high).contains(&row))
			.then(|| (row * self.wide + column) as usize)
	}

	fn get(
		&self,
		chunk: (i32, i32),
	) -> Option<&ChunkFacts> {
		self.chunks.get(self.index(chunk)?)?.as_deref()
	}

	/// The chunk for writing, the grid grown to hold it when it lies outside.
	fn chunk_mut(
		&mut self,
		chunk: (i32, i32),
	) -> &mut ChunkFacts {
		if self.index(chunk).is_none() {
			self.grow_to_hold(chunk);
		}
		let index = self.index(chunk).expect("the grid holds the chunk it grew for");
		Arc::make_mut(self.chunks[index].get_or_insert_with(Default::default))
	}

	fn grow_to_hold(
		&mut self,
		chunk: (i32, i32),
	) {
		let (low, high) = if self.chunks.is_empty() {
			(chunk, (chunk.0 + 1, chunk.1 + 1))
		} else {
			(
				(self.first.0.min(chunk.0), self.first.1.min(chunk.1)),
				(
					(self.first.0 + self.wide).max(chunk.0 + 1),
					(self.first.1 + self.high).max(chunk.1 + 1),
				),
			)
		};
		let mut grown = ChunkGrid {
			first: low,
			wide: high.0 - low.0,
			high: high.1 - low.1,
			chunks: Vec::new(),
		};
		grown.chunks.resize((grown.wide * grown.high) as usize, None);
		for row in 0..self.high {
			for column in 0..self.wide {
				let at = (self.first.0 + column, self.first.1 + row);
				let kept = self.chunks[(row * self.wide + column) as usize].take();
				if let Some(slot) = grown.index(at) {
					grown.chunks[slot] = kept;
				}
			}
		}
		*self = grown;
	}
}

impl Default for SquareMap {
	fn default() -> Self {
		SquareMap {
			bounds: Bounds::EVERYWHERE,
			grid: ChunkGrid::default(),
			sight: Sight::Listed(ListedSight::default()),
			open_sides: OpenSides::default(),
		}
	}
}

impl std::fmt::Debug for SquareMap {
	fn fmt(
		&self,
		f: &mut std::fmt::Formatter<'_>,
	) -> std::fmt::Result {
		write!(f, "SquareMap({} chunks)", self.grid.chunks.len())
	}
}

impl SquareMap {
	/// An empty map with listed sight, to put squares into by hand.
	pub fn new() -> SquareMap {
		SquareMap::default()
	}

	/// The map of the rectangle `low` up to `high` (squares) over the chunks `first` and the `chunks` after it, `wide` to a row. Its sight
	/// is worked out by `sight` when a rule asks.
	pub fn over_chunks(
		rectangle: ((i32, i32), (i32, i32)),
		first: (i32, i32),
		wide: i32,
		chunks: Vec<Option<Arc<ChunkFacts>>>,
		sight: Arc<dyn SightAnswers + Send + Sync>,
	) -> SquareMap {
		SquareMap::over(rectangle, first, wide, chunks, Sight::OnDemand(sight))
	}

	/// The same map with sight that is listed square by square afterwards ([`SquareMap::list_sight`]).
	pub fn over_chunks_with_listed_sight(
		rectangle: ((i32, i32), (i32, i32)),
		first: (i32, i32),
		wide: i32,
		chunks: Vec<Option<Arc<ChunkFacts>>>,
	) -> SquareMap {
		SquareMap::over(rectangle, first, wide, chunks, Sight::Listed(ListedSight::default()))
	}

	fn over(
		(low, high): ((i32, i32), (i32, i32)),
		first: (i32, i32),
		wide: i32,
		chunks: Vec<Option<Arc<ChunkFacts>>>,
		sight: Sight,
	) -> SquareMap {
		SquareMap {
			bounds: Bounds {
				low,
				high,
			},
			grid: ChunkGrid {
				first,
				wide,
				high: chunks.len() as i32 / wide.max(1),
				chunks,
			},
			sight,
			open_sides: OpenSides::default(),
		}
	}

	/// The sides of the player's square that sight passes across (the look-in of cutaway.md C8 reads them).
	pub fn set_open_sides(
		&mut self,
		sides: OpenSides,
	) {
		self.open_sides = sides;
	}

	pub fn open_sides(&self) -> OpenSides {
		self.open_sides
	}

	/// The chunks that cover a rectangle of squares: the first chunk and how many there are across and down.
	pub fn chunks_covering((low, high): ((i32, i32), (i32, i32))) -> ((i32, i32), (i32, i32)) {
		let chunk_of = |x: i32, y: i32| (x.div_euclid(CHUNK_SQUARES), y.div_euclid(CHUNK_SQUARES));
		let first = chunk_of(low.0, low.1);
		let last = chunk_of(high.0 - 1, high.1 - 1);
		(first, (last.0 - first.0 + 1, last.1 - first.1 + 1))
	}

	/// Adds a square that is not seen, to a map made by hand.
	pub fn insert(
		&mut self,
		place: Place,
		facts: SquareFacts,
	) {
		let (x, y, z) = place;
		let chunk = (x.div_euclid(CHUNK_SQUARES), y.div_euclid(CHUNK_SQUARES));
		let local = (x.rem_euclid(CHUNK_SQUARES), y.rem_euclid(CHUNK_SQUARES), z);
		self.grid.chunk_mut(chunk).set(local, facts);
	}

	/// Adds a square with the flags the player has for it, to a map made by hand whose sight is listed.
	pub fn insert_with_sight(
		&mut self,
		place: Place,
		facts: SquareFacts,
		(could_see, can_see): (bool, bool),
	) {
		self.insert(place, facts);
		self.list_sight(place, could_see, can_see);
	}

	/// Lists the flags the player has for a square, in a map whose sight is listed (any other map ignores it).
	pub fn list_sight(
		&mut self,
		place: Place,
		could_see: bool,
		can_see: bool,
	) {
		if let Sight::Listed(listed) = &mut self.sight {
			listed.set(place, could_see, can_see);
		}
	}

	/// The player could see the square: it exists and sight to it is not blocked.
	pub fn could_see(
		&self,
		x: i32,
		y: i32,
		z: i32,
	) -> bool {
		self.contains(x, y, z) && self.sight.answers().could_see((x, y, z))
	}

	/// The player can see the square: it exists, he could see it and it is inside his field of view.
	pub fn can_see(
		&self,
		x: i32,
		y: i32,
		z: i32,
	) -> bool {
		self.contains(x, y, z) && self.sight.answers().can_see((x, y, z))
	}

	pub fn get(
		&self,
		x: i32,
		y: i32,
		z: i32,
	) -> Option<&SquareFacts> {
		if !self.bounds.contains(x, y) {
			return None;
		}
		let chunk = (x.div_euclid(CHUNK_SQUARES), y.div_euclid(CHUNK_SQUARES));
		self.grid.get(chunk)?.get(x.rem_euclid(CHUNK_SQUARES), y.rem_euclid(CHUNK_SQUARES), z)
	}

	pub fn contains(
		&self,
		x: i32,
		y: i32,
		z: i32,
	) -> bool {
		self.get(x, y, z).is_some()
	}

	/// The room of a square; `None` for no room and for a square that does not exist.
	pub fn room_of(
		&self,
		x: i32,
		y: i32,
		z: i32,
	) -> Option<RoomKey> {
		self.get(x, y, z)?.room
	}

	/// The room of a square for the cut-away rules: its own or its roof room (C28).
	pub fn cutaway_room_of(
		&self,
		x: i32,
		y: i32,
		z: i32,
	) -> Option<RoomKey> {
		self.get(x, y, z)?.cutaway_room()
	}

	/// The building of the square's room for the cut-away rules: the room's own or the roof room's (C28).
	pub fn cutaway_building_of(
		&self,
		x: i32,
		y: i32,
		z: i32,
	) -> Option<BuildingRect> {
		self.get(x, y, z)?.cutaway_building()
	}

	pub fn building_of(
		&self,
		x: i32,
		y: i32,
		z: i32,
	) -> Option<BuildingRect> {
		self.get(x, y, z)?.building
	}

	/// Every place on a level, chunk by chunk.
	pub fn places_on(
		&self,
		z: i32,
	) -> impl Iterator<Item = Place> + '_ {
		(0..self.grid.high).flat_map(move |row| {
			(0..self.grid.wide).flat_map(move |column| self.places_in_chunk(row, column, z))
		})
	}

	fn places_in_chunk(
		&self,
		row: i32,
		column: i32,
		z: i32,
	) -> impl Iterator<Item = Place> + '_ {
		let chunk = (self.grid.first.0 + column, self.grid.first.1 + row);
		let facts = self.grid.get(chunk);
		(0..CHUNK_SQUARES).flat_map(move |local_y| {
			(0..CHUNK_SQUARES).filter_map(move |local_x| {
				facts?.get(local_x, local_y, z)?;
				let place =
					(chunk.0 * CHUNK_SQUARES + local_x, chunk.1 * CHUNK_SQUARES + local_y, z);
				self.bounds.contains(place.0, place.1).then_some(place)
			})
		})
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	struct Nothing;

	impl SightAnswers for Nothing {
		fn could_see(
			&self,
			_: Place,
		) -> bool {
			false
		}

		fn can_see(
			&self,
			_: Place,
		) -> bool {
			false
		}
	}

	fn facts(objects: usize) -> SquareFacts {
		SquareFacts {
			object_count: objects,
			..SquareFacts::default()
		}
	}

	/// The chunks (1, 1) and (2, 1) with a square in each of the places given, over the rectangle `rectangle`.
	fn map_over(
		rectangle: ((i32, i32), (i32, i32)),
		places: &[Place],
	) -> SquareMap {
		let mut chunks = vec![Some(ChunkFacts::default()), Some(ChunkFacts::default())];
		for &(x, y, z) in places {
			let chunk =
				chunks[(x.div_euclid(CHUNK_SQUARES) - 1) as usize].as_mut().expect("a chunk");
			chunk.set((x.rem_euclid(CHUNK_SQUARES), y.rem_euclid(CHUNK_SQUARES), z), facts(1));
		}
		let chunks = chunks.into_iter().map(|chunk| chunk.map(Arc::new)).collect();
		SquareMap::over_chunks(rectangle, (1, 1), 2, chunks, Arc::new(Nothing))
	}

	#[test]
	fn a_square_outside_the_rectangle_does_not_exist_even_when_its_chunk_holds_it() {
		let places = [(9, 9, 0), (12, 9, 0), (17, 10, 1)];
		let map = map_over(((10, 8), (18, 16)), &places);
		assert!(!map.contains(9, 9, 0), "west of the rectangle");
		assert!(map.contains(12, 9, 0) && map.contains(17, 10, 1));
		assert!(!map.contains(18, 10, 1), "in no chunk of the grid");
	}

	#[test]
	fn the_places_of_a_level_are_the_squares_inside_the_rectangle_on_that_level() {
		let places = [(9, 9, 0), (12, 9, 0), (17, 10, 1), (15, 15, 0)];
		let map = map_over(((10, 8), (18, 16)), &places);
		let mut level_0: Vec<Place> = map.places_on(0).collect();
		level_0.sort_unstable();
		assert_eq!(level_0, [(12, 9, 0), (15, 15, 0)]);
		assert_eq!(map.places_on(1).collect::<Vec<_>>(), [(17, 10, 1)]);
		assert_eq!(map.places_on(2).count(), 0);
	}

	#[test]
	fn a_map_made_by_hand_grows_to_hold_squares_in_any_chunk() {
		let mut map = SquareMap::new();
		map.insert((-3, 40, 0), facts(1));
		map.insert((70, -9, 2), facts(2));
		map.insert((5, 5, 0), facts(3));
		assert_eq!(map.get(-3, 40, 0).map(|f| f.object_count), Some(1));
		assert_eq!(map.get(70, -9, 2).map(|f| f.object_count), Some(2));
		assert_eq!(map.get(5, 5, 0).map(|f| f.object_count), Some(3));
		assert!(map.get(5, 5, 1).is_none() && map.get(6, 5, 0).is_none());
	}

	#[test]
	fn a_square_that_does_not_exist_is_never_seen() {
		let mut map = SquareMap::new();
		map.insert_with_sight((4, 4, 0), facts(1), (true, true));
		assert!(map.could_see(4, 4, 0) && map.can_see(4, 4, 0));
		assert!(!map.could_see(5, 4, 0) && !map.can_see(5, 4, 0));
	}
}
