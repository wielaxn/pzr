//! The played character as the menu's builder needs it: the number of the player, its square and the room it stands in.

use pz_world::{ObjectKind, ObjectState, RoomId, SquarePos, WorldView};

use crate::support::host::Host;
use crate::support::target::Target;
use crate::support::world_view::FIRST_LOCAL_PLAYER;

/// The entity of local player `index`; only the first player exists.
pub fn player_target(
	host: &Host,
	index: i64,
) -> Option<Target> {
	host.client().local_player.get().filter(|_| index == FIRST_LOCAL_PLAYER).map(Target::Player)
}

/// The square the player stands on.
pub fn player_square(
	host: &Host,
	player: Target,
) -> SquarePos {
	let [x, y, z] = host.position(player);
	SquarePos::new(x.floor() as i32, y.floor() as i32, z.floor() as i32)
}

/// The room a square is in; `None` outdoors.
pub fn room_of(
	world: &dyn WorldView,
	square: SquarePos,
) -> Option<RoomId> {
	world.room_at(square).map(|room| RoomId(room.id))
}

/// Whether the player stands in the room of one of these squares (WI5: the room of the door's square or of the one across it).
pub fn stands_in_room_of(
	world: &dyn WorldView,
	player_square: SquarePos,
	squares: &[SquarePos],
) -> bool {
	room_of(world, player_square).is_some_and(|room| squares.iter().any(|square| room_of(world, *square) == Some(room)))
}

/// The curtain object of the square, with its place in the square's list and whether it is open.
pub fn curtain_on(
	world: &dyn WorldView,
	square: SquarePos,
) -> Option<(usize, bool)> {
	let found = world.square(square)?;
	found.objects().enumerate().find_map(|(index, object)| {
		if object.kind() != ObjectKind::Curtain {
			return None;
		}
		match object.state(world.tiles()) {
			ObjectState::Curtain {
				open,
			} => Some((index, open)),
			_ => None,
		}
	})
}

/// A Lua value that is an object of the map: its place in its square's list and kind.
pub fn map_object_of(
	host: &Host,
	value: Option<&pz_lua::Value>,
) -> Option<(u32, crate::support::object_book::MapPlace)> {
	let bits = value?.as_object()?.bits;
	let Target::Object(object) = host.target_of(bits)? else {
		return None;
	};
	Some((object, host.object_book().map_place_of(object)?))
}

/// The number the Lua passed for a player.
pub fn player_number(value: Option<&pz_lua::Value>) -> i64 {
	value.and_then(pz_lua::Value::as_number).map_or(FIRST_LOCAL_PLAYER, |number| number as i64)
}

/// `facts.sameRoom(object, player)`: whether the player stands in the room of the object's square.
pub fn same_room(
	_lua: &pz_lua::Lua,
	host: &Host,
	args: &[pz_lua::Value],
) -> Result<Vec<pz_lua::Value>, pz_lua::LuaError> {
	let same = map_object_of(host, args.first()).zip(player_target(host, player_number(args.get(1)))).is_some_and(
		|((_, place), player)| {
			let Some(terrain) = host.terrain() else {
				return false;
			};
			let world = terrain.read();
			let square = crate::support::map_squares::position_of(place.square);
			stands_in_room_of(&*world, player_square(host, player), &[square])
		},
	);
	Ok(vec![pz_lua::Value::Bool(same)])
}
