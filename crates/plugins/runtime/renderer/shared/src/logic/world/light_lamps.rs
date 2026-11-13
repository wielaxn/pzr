//! The lights of a chunk's objects: the tile light data read at load, which objects are lamps, room switches or other lights, and the
//! facts the power rule reads (`spec/render/lighting-sources.md` LT3 to LT6, `lighting-switches.md` LS-S1 to LS-S8). The light switches' states
//! and the sources they make are decided when a picture's light is made (`lighting::lamp_sources`).

use pz_world::{ChunkPos, Level, ObjectKind, SquarePos, WorldView};

use super::RenderWorld;

/// The edge of a chunk in squares.
const CHUNK_SIDE: i32 = 8;
/// The tile properties that make a light.
const LIGHT_BYTE_KEYS: [&str; 3] = ["lightR", "lightG", "lightB"];
const LIGHT_RADIUS_KEY: &str = "LightRadius";
const STREET_LIGHT_KEY: &str = "streetlight";
/// LT4: the radius of a light of a map object whose tile gives none.
const DEFAULT_RADIUS: i32 = 10;
/// LS-S5: a lamp has power when a building square is within this many squares of it, in every direction.
const POWER_REACH_SQUARES: i32 = 1;

/// What an object that gives light is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LampKind {
	/// A light switch object whose tile has light data: a lamp that is a source of its own (LT4).
	Lamp,
	/// A light switch object whose tile has none: it switches the light of its room (LT4, LT5).
	RoomSwitch,
	/// Any other object whose tile has light data: a sign, a fridge, a neon (LS-S8).
	Fixture,
}

/// One object of a chunk that gives light, or switches the light of its room.
#[derive(Debug, Clone, PartialEq)]
pub struct LampFact {
	pub place: (i32, i32),
	pub kind: LampKind,
	/// The tile's colour bytes (zero for a room switch).
	pub colour: [u8; 3],
	pub radius: i32,
	/// The tile is a street light: lit only at night (LS-S7).
	pub is_street_light: bool,
	/// The world's state of the switch: on or off (a fixture is on).
	pub is_on: bool,
	/// The room of the square, as the map gives it.
	pub room: Option<i64>,
	/// A building square lies within one square of the lamp or beneath it (LS-S5): the grid reaches it before the shut-off day.
	pub has_grid_power: bool,
}

/// The lamps of a chunk on one level, in the order of their squares.
pub(super) fn read_chunk_lamps(
	world: &RenderWorld<'_>,
	chunk: ChunkPos,
	level: Level,
) -> Vec<LampFact> {
	let view = world.view();
	let low = (chunk.0 * CHUNK_SIDE, chunk.1 * CHUNK_SIDE);
	let mut lamps = Vec::new();
	for row in 0..CHUNK_SIDE {
		for column in 0..CHUNK_SIDE {
			let pos = SquarePos::new(low.0 + column, low.1 + row, level);
			let Some(square) = view.square(pos) else {
				continue;
			};
			for object in square.objects() {
				if let Some(lamp) = lamp_of(view, pos, object) {
					lamps.push(lamp);
				}
			}
		}
	}
	lamps
}

fn lamp_of(
	view: &dyn WorldView,
	pos: SquarePos,
	object: pz_world::ObjectRef<'_>,
) -> Option<LampFact> {
	let tiles = view.tiles();
	let sprite = tiles.sprite(object.sprite())?;
	let colour = light_bytes(sprite);
	let is_switch = object.kind() == ObjectKind::LightSwitch;
	let kind = match (is_switch, colour.is_some()) {
		(true, true) => LampKind::Lamp,
		(true, false) => LampKind::RoomSwitch,
		(false, true) => LampKind::Fixture,
		(false, false) => return None,
	};
	let is_on = match view.object_state(object) {
		pz_world::ObjectState::LightSwitch {
			on,
		} => on,
		_ => true,
	};
	Some(LampFact {
		place: (pos.x, pos.y),
		kind,
		colour: colour.unwrap_or([0; 3]),
		radius: radius_of(sprite),
		is_street_light: sprite.property(STREET_LIGHT_KEY).is_some(),
		is_on,
		room: view.room_at(pos).map(|room| room.id),
		has_grid_power: has_a_building_square_near(view, pos),
	})
}

/// LT3: the three colour bytes of a tile, `None` when it has no light data.
fn light_bytes(sprite: &pz_data_tiles::Sprite) -> Option<[u8; 3]> {
	let byte = |key: &str| sprite.property(key)?.trim().parse::<u8>().ok();
	let [red, green, blue] = LIGHT_BYTE_KEYS.map(byte);
	Some([red?, green?, blue?])
}

/// LT3, LT4: the radius the tile gives, the default when it gives none or zero.
fn radius_of(sprite: &pz_data_tiles::Sprite) -> i32 {
	sprite
		.property(LIGHT_RADIUS_KEY)
		.and_then(|text| text.trim().parse::<i32>().ok())
		.filter(|radius| *radius > 0)
		.unwrap_or(DEFAULT_RADIUS)
}

/// LS-S5: whether the grid reaches a lamp on the square: a building square lies within one square of it, or beneath it.
pub(super) fn has_a_building_square_near(
	view: &dyn WorldView,
	pos: SquarePos,
) -> bool {
	let reach = POWER_REACH_SQUARES;
	(-reach..=reach).any(|dx| {
		(-reach..=reach).any(|dy| {
			[0, -1].iter().any(|dz| {
				view.room_at(SquarePos::new(pos.x + dx, pos.y + dy, pos.z + dz)).is_some()
			})
		})
	})
}
