//! Zombies in rooms (spec `sim/zombie-population.md` P6, P14, P14b).
//!
//! Each building rolls once when the chunk of its north-west corner is made: with a small chance it gets a group of zombies in one
//! of its rooms, all in one outfit. The roll does not look at the stored intensity of any chunk. A building is attributed to one
//! chunk so that a building spread over four chunks is not rolled four times. The roll is made again, with its own chance, when
//! that chunk is made real again from records (P14b: the cause is open).

use std::collections::BTreeMap;

use pz_actors::placement::Position;
use pz_core::WorldRng;
use pz_world::WorldView;
use pz_world::view::{BuildingId, ChunkPos};
use pz_world::zombie_map::CHUNK_SQUARES;

use super::look::ZombieLook;
use super::outfits::OutfitMix;
use super::tunables::IndoorTunables;

/// The buildings of the map by the chunk of their north-west corner.
#[derive(Debug, Default)]
pub struct BuildingIndex {
	by_anchor: BTreeMap<ChunkPos, Vec<BuildingId>>,
}

impl BuildingIndex {
	/// Indexes the listed buildings of a world (a building listed twice counts once).
	pub fn build(world: &dyn WorldView) -> BuildingIndex {
		let mut by_anchor: BTreeMap<ChunkPos, Vec<BuildingId>> = BTreeMap::new();
		for id in world.listed_buildings() {
			let bounds = world.building(id).bounds;
			if bounds.x2 < bounds.x || bounds.y2 < bounds.y {
				continue;
			}
			let anchor = (
				bounds.x.div_euclid(CHUNK_SQUARES),
				bounds.y.div_euclid(CHUNK_SQUARES),
			);
			let list = by_anchor.entry(anchor).or_default();
			if !list.contains(&id) {
				list.push(id);
			}
		}
		BuildingIndex { by_anchor }
	}

	/// The buildings whose corner is in this chunk.
	pub fn anchored_in(&self, chunk: ChunkPos) -> &[BuildingId] {
		self.by_anchor.get(&chunk).map_or(&[], Vec::as_slice)
	}
}

/// A zombie made in a room.
#[derive(Debug, Clone, PartialEq)]
pub struct RoomZombie {
	/// Where it stands.
	pub position: Position,
	/// Its outfit and sex.
	pub look: ZombieLook,
}

/// The squares of one room that lie in the chunk, with the room's level.
struct RoomSquares {
	level: i32,
	squares: Vec<(i32, i32)>,
}

/// The zombies that the buildings anchored in `chunk` get from one roll each, with the given chance of a group.
pub fn roll_room_groups(
	world: &dyn WorldView,
	index: &BuildingIndex,
	chunk: ChunkPos,
	chance: f64,
	setup: (&IndoorTunables, &OutfitMix),
	rng: &mut WorldRng,
) -> Vec<RoomZombie> {
	let (tunables, mix) = setup;
	let mut made = Vec::new();
	for &building in index.anchored_in(chunk) {
		if !rng.chance(chance) {
			continue;
		}
		let rooms = rooms_in_chunk(world, building, chunk);
		let Some(room) = pick_room(&rooms, tunables.upper_level_share, rng) else {
			continue;
		};
		made.extend(make_group(room, tunables, mix, rng));
	}
	made
}

fn rooms_in_chunk(
	world: &dyn WorldView,
	building: BuildingId,
	chunk: ChunkPos,
) -> Vec<RoomSquares> {
	let (x0, y0) = (chunk.0 * CHUNK_SQUARES, chunk.1 * CHUNK_SQUARES);
	world
		.rooms_of_building(building)
		.filter_map(|room| {
			let mut squares = Vec::new();
			for rect in &room.rects {
				let (low_x, high_x) = (
					rect.x.max(x0),
					(rect.x + rect.width).min(x0 + CHUNK_SQUARES),
				);
				let (low_y, high_y) = (
					rect.y.max(y0),
					(rect.y + rect.height).min(y0 + CHUNK_SQUARES),
				);
				for y in low_y..high_y {
					for x in low_x..high_x {
						if !squares.contains(&(x, y)) {
							squares.push((x, y));
						}
					}
				}
			}
			(!squares.is_empty()).then_some(RoomSquares {
				level: room.level,
				squares,
			})
		})
		.collect()
}

/// P6: nearly every group stood on the ground level (105 of 107).
fn pick_room<'r>(
	rooms: &'r [RoomSquares],
	upper_level_share: f64,
	rng: &mut WorldRng,
) -> Option<&'r RoomSquares> {
	let want_upper = rng.chance(upper_level_share);
	let on_wanted_level: Vec<&RoomSquares> = rooms
		.iter()
		.filter(|room| (room.level != 0) == want_upper)
		.collect();
	let pool: Vec<&RoomSquares> = if on_wanted_level.is_empty() {
		rooms.iter().collect()
	} else {
		on_wanted_level
	};
	match pool.len() {
		0 => None,
		count => Some(pool[rng.below(count as u64) as usize]),
	}
}

fn make_group(
	room: &RoomSquares,
	tunables: &IndoorTunables,
	mix: &OutfitMix,
	rng: &mut WorldRng,
) -> Vec<RoomZombie> {
	let outfit = mix.room_group(rng);
	(0..draw_group_size(&tunables.group_size_weights, rng))
		.map(|_| {
			let (x, y) = room.squares[rng.below(room.squares.len() as u64) as usize];
			RoomZombie {
				position: Position {
					x: f64::from(x) + rng.unit_f64(),
					y: f64::from(y) + rng.unit_f64(),
					level: room.level,
				},
				look: ZombieLook {
					outfit: outfit.clone(),
					female: rng.chance(tunables.female_share),
				},
			}
		})
		.collect()
}

fn draw_group_size(weights: &[(u32, u32)], rng: &mut WorldRng) -> u32 {
	let total: u64 = weights.iter().map(|&(_, weight)| u64::from(weight)).sum();
	let mut ticket = rng.below(total);
	for &(size, weight) in weights {
		if ticket < u64::from(weight) {
			return size;
		}
		ticket -= u64::from(weight);
	}
	1
}
