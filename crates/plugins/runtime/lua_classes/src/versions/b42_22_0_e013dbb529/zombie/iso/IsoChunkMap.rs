//! The Lua class `zombie.iso.IsoChunkMap`: the square of chunks kept loaded around a player (spec/sim/live-start.md LS8). The tile bounds are the
//! window's lowest square and the square after its highest, per axis; the width is the window's width in squares.

use std::rc::Rc;

use pz_lua::{ClassDef, Return};
use pz_world::ChunkWindow;

use crate::support::client::state_class::{Cx, StateClass, object};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use pz_data_maps::grid::CHUNK_SQUARES;

pub const LONG_NAME: &str = "zombie.iso.IsoChunkMap";
pub const CLASS_NAME: &str = "IsoChunkMap";
/// The raw name of the chunk map of player 0, the one a solo game has.
const LOCAL_PLAYER_MAP: u64 = 0;

/// The chunk map object of the player the loaded window belongs to; none before a window is loaded or for another player.
pub fn chunk_map_of_player(
	client: &ClientState,
	player: i64,
) -> Return {
	let loaded = client.chunk_window.get().is_some();
	if loaded && player == i64::from(LOCAL_PLAYER_MAP as u32) {
		object(CLASS_NAME, LOCAL_PLAYER_MAP)
	} else {
		Return::Null
	}
}

fn with_window(
	c: &Cx<'_, '_, ClientState>,
	read: impl FnOnce(&ChunkWindow) -> i32,
) -> Return {
	Return::Int(c.state.chunk_window.get().map_or(0, |window| i64::from(read(&window))))
}

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.method("getWorldXMinTiles", &[], "int", |c| {
			Ok(with_window(c, |window| window.tile_bounds().low.0))
		})
		.method("getWorldXMaxTiles", &[], "int", |c| {
			Ok(with_window(c, |window| window.tile_bounds().high.0))
		})
		.method("getWorldYMinTiles", &[], "int", |c| {
			Ok(with_window(c, |window| window.tile_bounds().low.1))
		})
		.method("getWorldYMaxTiles", &[], "int", |c| {
			Ok(with_window(c, |window| window.tile_bounds().high.1))
		})
		.method("getWidthInTiles", &[], "int", |c| {
			Ok(with_window(c, |window| window.width() * CHUNK_SQUARES))
		})
		.build()
}
