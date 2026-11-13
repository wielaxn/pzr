//! The zombie-free start (spec/sim/live-start.md LS11, spec/sim/player-creation.md PW5): the building of the start, and by the sandbox option
//! `ZombieLore.PlayerSpawnZombieRemoval` the squares round it, is registered as a place where no zombie is put for the first seconds of the game.

use pz_actors::OptionSource;
use pz_lua_classes::support::client::started_world::StartPlace;
use pz_lua_classes::support::host::Host;
use pz_world::view::SquarePos;
use pz_world::{SpawnRemoval, ZombieFreePlace};

use crate::logic::flow::context::FlowContext;

/// The sandbox option that says how wide the zombie-free place is.
const SPAWN_REMOVAL_OPTION: &str = "ZombieLore.PlayerSpawnZombieRemoval";
/// What the option holds when the table has no value for it: the default of every preset.
const DEFAULT_SPAWN_REMOVAL: u8 = 1;

/// Registers the place for the start `place` with the world the build made, to be handed to the population when the game starts. A start outside any
/// building registers nothing, and so does the option at 4.
pub(super) fn register_zombie_free_start(
	cx: &FlowContext<'_>,
	host: &Host,
	place: &StartPlace,
) {
	let removal = SpawnRemoval::from_option(spawn_removal_option(host));
	let mut kept = cx.client.started_world.borrow_mut();
	let Some(started) = kept.as_mut() else {
		return;
	};
	let square = SquarePos::new(place.x, place.y, place.z);
	started.zombie_free = ZombieFreePlace::for_start(&started.map, square, removal);
}

fn spawn_removal_option(host: &Host) -> u8 {
	let value = host.options().sandbox_whole(SPAWN_REMOVAL_OPTION);
	value.and_then(|value| u8::try_from(value).ok()).unwrap_or(DEFAULT_SPAWN_REMOVAL)
}
