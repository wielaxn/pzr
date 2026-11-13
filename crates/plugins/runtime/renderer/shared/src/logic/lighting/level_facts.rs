//! The light facts of one level over an area, as arrays: what the light rules read of the world, ready for the many questions a grid asks.

use pz_light::{EdgeLight, Light, LightArea, LightSurroundings, light_of_room, light_of_sources};
use pz_vision::ChunkSeen;
use pz_world::Level;

use super::SeenSquares;
use super::lamp_sources::{LampRules, ROOM_LIGHT, lamp_light};
use std::sync::Arc;

use crate::world::{ChunkLightFacts, LampFact, LampField, LampFieldKey, RenderWorld};

/// LT5: how far a lit room's light reaches outside the room, in squares (measured at the windows of a room of the doorway house: linear over 7).
const ROOM_SHINE_REACH: i32 = 7;
/// The edge of a chunk in squares.
const CHUNK_SIDE: i32 = 8;

/// The squares of an area on one level: which exist, which are open to the sky, which the player has seen, and how light crosses the edge from
/// each to the square east and the one south of it. Squares outside the area are absent.
pub struct LevelFacts {
	area: LightArea,
	/// The squares the lamps' light is made for: the ones the grids need. It is smaller than `area`, which also holds what the flow of daylight reads.
	lit: LightArea,
	present: Vec<bool>,
	open: Vec<bool>,
	seen: Vec<bool>,
	east: Vec<EdgeLight>,
	south: Vec<EdgeLight>,
	/// The room of each square, as the map gives it.
	room: Vec<Option<i64>>,
	/// What the lamps of the level and the lit rooms light each square with.
	lamp_field: Option<Arc<LampField>>,
}

impl LevelFacts {
	/// The facts of `area` on `level` from the world's chunks. A square counts as seen when the memory says so, on every level.
	pub fn of(
		world: &RenderWorld<'_>,
		area: LightArea,
		level: Level,
		seen: &SeenSquares,
		lamp_rules: &LampRules<'_>,
		lit: LightArea,
	) -> LevelFacts {
		let count = area.square_count();
		let mut facts = LevelFacts {
			area,
			lit,
			present: vec![false; count],
			open: vec![false; count],
			seen: vec![false; count],
			east: vec![EdgeLight::Stopped; count],
			south: vec![EdgeLight::Stopped; count],
			room: vec![None; count],
			lamp_field: None,
		};
		let mut lamp_chunks: Vec<Arc<ChunkLightFacts>> = Vec::new();
		let mut chunk_identity: Vec<usize> = Vec::new();
		for chunk_y in area.low.1.div_euclid(CHUNK_SIDE)..=(area.high.1 - 1).div_euclid(CHUNK_SIDE)
		{
			for chunk_x in
				area.low.0.div_euclid(CHUNK_SIDE)..=(area.high.0 - 1).div_euclid(CHUNK_SIDE)
			{
				let chunk = (chunk_x, chunk_y);
				let chunk_facts = world.chunk_light_facts(chunk, level);
				chunk_identity.push(Arc::as_ptr(&chunk_facts) as usize);
				let counted = seen_through_column(world, chunk, level, &chunk_facts, seen);
				facts.take_chunk(chunk, &chunk_facts, counted);
				if !chunk_facts.lamps().is_empty() {
					lamp_chunks.push(chunk_facts.clone());
				}
			}
		}
		facts.light_the_lamps(
			lamp_chunks.iter().flat_map(|chunk| chunk.lamps()),
			level,
			lamp_rules,
			world,
			chunk_identity,
		);
		facts
	}

	/// What the lamps of the level and the rooms they light give each square: a lit room's colour on its squares and fading outside them (the
	/// ground's kind of light), and the lamps' fall-off in a clear line (Li9: the larger of the two).
	fn light_the_lamps<'a>(
		&mut self,
		lamps: impl Iterator<Item = &'a LampFact>,
		level: Level,
		rules: &LampRules<'_>,
		world: &RenderWorld<'_>,
		chunk_facts: Vec<usize>,
	) {
		let made = lamp_light(lamps, level, rules, &|x, y| self.is_seen(x, y));
		if made.plain.is_empty() && made.switched.is_empty() && made.lit_rooms.is_empty() {
			return;
		}
		let key = LampFieldKey {
			area: self.area,
			lit: self.lit,
			chunk_facts,
			switched: made.switched,
			plain: made.plain,
			lit_rooms: made.lit_rooms,
		};
		// pzr:opt D212 the lamps' and lit rooms' light of a level is kept while the chunk facts, the lamps and the area are the same (proof: `light_probe_house.rs` test `the_kept_lamp_light_equals_the_light_made_afresh`)
		let field = match world.lamp_fields().and_then(|cache| cache.kept(level, &key)) {
			Some(kept) => kept,
			None => {
				let made = Arc::new(self.lamp_field(&key));
				if let Some(cache) = world.lamp_fields() {
					cache.keep(level, key, made.clone());
				}
				made
			}
		};
		self.lamp_field = Some(field);
	}

	/// What the plain sources, the lamps and the lit rooms of `key` give the squares of the level.
	fn lamp_field(
		&self,
		key: &LampFieldKey,
	) -> LampField {
		let source_light = if key.plain.is_empty() {
			Vec::new()
		} else {
			light_of_sources(self.lit, &key.plain, self)
		};
		let mut shining = light_of_sources(self.lit, &key.switched, self);
		if !key.lit_rooms.is_empty() {
			let room_squares: Vec<(i32, i32)> = self
				.lit
				.grown(ROOM_SHINE_REACH)
				.squares()
				.filter(|&(x, y)| {
					self.room_at(x, y).is_some_and(|room| key.lit_rooms.contains(&room))
				})
				.collect();
			let rooms = light_of_room(self.lit, &room_squares, ROOM_LIGHT, ROOM_SHINE_REACH, self);
			for (lamp, room) in shining.iter_mut().zip(&rooms) {
				*lamp = lamp.brightest_of(*room);
			}
		}
		LampField {
			source_light,
			room_light: shining,
		}
	}

	fn room_at(
		&self,
		x: i32,
		y: i32,
	) -> Option<i64> {
		self.slot(x, y).and_then(|slot| self.room[slot])
	}

	fn take_chunk(
		&mut self,
		chunk: (i32, i32),
		facts: &ChunkLightFacts,
		counted: ChunkSeen,
	) {
		let (low_x, low_y) = (chunk.0 * CHUNK_SIDE, chunk.1 * CHUNK_SIDE);
		for row in 0..CHUNK_SIDE {
			for column in 0..CHUNK_SIDE {
				let Some(slot) = self.area.slot(low_x + column, low_y + row) else {
					continue;
				};
				self.present[slot] = facts.is_present(column, row);
				self.open[slot] = facts.is_open(column, row);
				self.east[slot] = facts.east(column, row);
				self.south[slot] = facts.south(column, row);
				self.room[slot] = facts.room(column, row);
				let local = pz_world::LocalPos {
					x: column as u8,
					y: row as u8,
				};
				self.seen[slot] = counted.is_seen(local);
			}
		}
	}

	fn slot(
		&self,
		x: i32,
		y: i32,
	) -> Option<usize> {
		self.area.slot(x, y)
	}
}

/// The squares of a chunk level that count as seen for the light: the ones the memory marks, and the ones with no solid floor of their own over a
/// square that counts as seen, through every level down until a square has a floor (what hangs in the air above a seen street counts as seen).
// pzr:dev D215 a square with no solid floor counts as seen when the square under it does, through every level until a floor, so what hangs in the air above a seen street (a lamp's head, a wire) is lit; until the sight across levels models it
fn seen_through_column(
	world: &RenderWorld<'_>,
	chunk: (i32, i32),
	level: Level,
	facts: &ChunkLightFacts,
	seen: &SeenSquares,
) -> ChunkSeen {
	let own = seen.chunk_bits(chunk, level).0;
	let mut counted = own;
	let mut reaching = unfloored_squares(facts) & !own;
	let lowest = world.view().chunk(chunk).map_or(level, |loaded| *loaded.levels().start());
	let mut under = level - 1;
	while reaching != 0 && under >= lowest {
		let under_facts = world.chunk_light_facts(chunk, under);
		let under_seen = seen.chunk_bits(chunk, under).0;
		counted |= reaching & under_seen;
		reaching &= !under_seen & unfloored_squares(&under_facts);
		under -= 1;
	}
	ChunkSeen(counted)
}

/// The squares of a chunk level with no solid floor of their own, one bit per square by local place `y * 8 + x`.
fn unfloored_squares(facts: &ChunkLightFacts) -> u64 {
	let mut squares = 0u64;
	for row in 0..CHUNK_SIDE {
		for column in 0..CHUNK_SIDE {
			if !facts.has_floor(column, row) {
				squares |= 1 << (row * CHUNK_SIDE + column);
			}
		}
	}
	squares
}

impl LightSurroundings for LevelFacts {
	fn light_of_sources(
		&self,
		x: i32,
		y: i32,
	) -> Light {
		let field = self.lamp_field.as_ref();
		self.lit
			.slot(x, y)
			.and_then(|slot| field?.source_light.get(slot))
			.copied()
			.unwrap_or(Light::BLACK)
	}

	fn light_of_rooms(
		&self,
		x: i32,
		y: i32,
	) -> Light {
		let field = self.lamp_field.as_ref();
		self.lit
			.slot(x, y)
			.and_then(|slot| field?.room_light.get(slot))
			.copied()
			.unwrap_or(Light::BLACK)
	}

	fn has_square(
		&self,
		x: i32,
		y: i32,
	) -> bool {
		self.slot(x, y).is_some_and(|slot| self.present[slot])
	}

	fn is_open_to_sky(
		&self,
		x: i32,
		y: i32,
	) -> bool {
		self.slot(x, y).is_some_and(|slot| self.open[slot])
	}

	fn is_seen(
		&self,
		x: i32,
		y: i32,
	) -> bool {
		self.slot(x, y).is_some_and(|slot| self.seen[slot])
	}

	fn edge_between(
		&self,
		from: (i32, i32),
		to: (i32, i32),
	) -> EdgeLight {
		// the edge between two side neighbours is kept with the one to the north or the west
		let (near, direction_is_east) = match (to.0 - from.0, to.1 - from.1) {
			(1, 0) => (from, true),
			(-1, 0) => (to, true),
			(0, 1) => (from, false),
			(0, -1) => (to, false),
			_ => return EdgeLight::Stopped,
		};
		let Some(slot) = self.slot(near.0, near.1) else {
			return EdgeLight::Stopped;
		};
		if direction_is_east {
			self.east[slot]
		} else {
			self.south[slot]
		}
	}
}
