//! What the game's map says about the squares the Lua asks about: whether a square exists, which objects stand on it and what its floor and furniture
//! are (spec: world-containers.md WC4, WC5; movement-combat.md W2). With no map given to the host the squares are the cell's stand-ins and these
//! questions answer for open ground.

use pz_world::{ObjectKind, SharedTerrain, SquareFlags, SquarePos};

use crate::support::host::Host;
use crate::support::target::Square;

/// The square of the map a Lua square names.
pub fn position_of(square: Square) -> SquarePos {
	SquarePos::new(square.x, square.y, square.z)
}

/// What one object standing on a square is, as the Lua needs to build its object.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MapObjectFacts {
	/// The object's place in the square's list of the map (the list the map keeps, items on the floor included).
	pub index: usize,
	/// The name of the sprite the object shows.
	pub sprite: String,
	pub kind: ObjectKind,
}

/// Whether the square exists: the map has it (its chunk is made and it holds something on that level). With no map every square exists.
pub fn square_exists(
	host: &Host,
	square: Square,
) -> bool {
	match host.terrain() {
		Some(terrain) => terrain.read().square(position_of(square)).is_some(),
		// pzr:dev D433 with no map given to the host every square exists and is open ground: the stock's squares exist only where the map has them
		None => true,
	}
}

/// The objects of the square in the map's order, the pictureless places of saved floor items left out (the item store holds those items). Empty for a square
/// the map does not have and for a host with no map.
pub fn objects_of(
	terrain: &SharedTerrain,
	square: Square,
) -> Vec<MapObjectFacts> {
	let world = terrain.read();
	let Some(found) = world.square(position_of(square)) else {
		return Vec::new();
	};
	found
		.objects()
		.enumerate()
		.filter(|(_, object)| object.kind() != ObjectKind::WorldItem)
		.map(|(index, object)| MapObjectFacts {
			index,
			sprite: world.tiles().name(object.sprite()).to_owned(),
			kind: object.kind(),
		})
		.collect()
}

/// The name of the sprite the map's object at this place of a square's list shows now (a door shows its open or shut picture); `None` when the map has no
/// such object or the host has no map.
pub fn shown_sprite_name(
	host: &Host,
	square: Square,
	index: usize,
) -> Option<String> {
	let terrain = host.terrain()?;
	let world = terrain.read();
	let object = world.square(position_of(square))?.object(index)?;
	Some(world.tiles().name(object.sprite()).to_owned())
}

/// What the square's objects make of it, for the questions a drop asks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SquareBody {
	/// A floor a character stands on (the flag of the floor tiles).
	pub solid_floor: bool,
	/// A solid object fills the square.
	pub solid: bool,
	/// A furniture object fills the square but can be seen over (`solidtrans`).
	pub solid_trans: bool,
}

/// The floor and furniture facts of the square; `None` when the map has no such square.
pub fn body_of(
	terrain: &SharedTerrain,
	square: Square,
) -> Option<SquareBody> {
	let world = terrain.read();
	let found = world.square(position_of(square))?;
	let flags = found.flags();
	let solid_trans =
		found.objects().any(|object| world.tiles().walk_facts(object.sprite()).solid_trans);
	Some(SquareBody {
		solid_floor: flags.has(SquareFlags::SOLID_FLOOR),
		solid: flags.has(SquareFlags::SOLID),
		solid_trans,
	})
}
