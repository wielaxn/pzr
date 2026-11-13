//! The zombie population a game starts with (spec/sim/live-start.md LS11, LS19; spec/sim/zombie-population.md): the sandbox options of the game decide how
//! many zombies the chunks round the player hold, the loaded area is the chunk window of the build, and the place round the start is kept free for the
//! first seconds.

use pz_lua_api::StartPlace;
use pz_options::SandboxVariables;
use pz_world::{ChunkWindow, WorldMap, WorldView, ZombieFreePlace};
use pz_zombies::Population;
use pz_zombies::logic::population::LoadedAreaShape;

// pzr:dev D352 the zombie-free place is kept free for 10 seconds of game updates, not 10 seconds of wall time
/// How long no zombie is put on the start's zombie-free place, in seconds (live-start LS11).
const ZOMBIE_FREE_SECONDS: u32 = 10;
// pzr:dev D351 the stored zombie intensity is read for the window and 24 chunks past it round the start: further out the population finds none
/// How many chunks past the window the stored zombie intensity is read for, so that a player who walks away from the start finds zombies in the chunks
/// it comes to.
const INTENSITY_RESERVE_CHUNKS: i32 = 24;

/// The population of the game: the options of `sandbox`, the loaded area of the window's width round the player, the stored intensity read round the
/// start, and `zombie_free` registered for the first seconds (`ticks_per_second` updates make one). Its draws follow the seed of the world, so two worlds
/// of one start place do not hold the same zombies.
pub fn start_population(
	map: &WorldMap,
	sandbox: &SandboxVariables,
	(place, window): (&StartPlace, ChunkWindow),
	(zombie_free, ticks_per_second): (Option<ZombieFreePlace>, u32),
) -> Population {
	let reach = window.width() / 2;
	let shape = LoadedAreaShape {
		west: reach,
		east: reach,
		north: reach,
		south: reach,
	};
	let reading = ((place.x, place.y), reach + INTENSITY_RESERVE_CHUNKS);
	let seed = map.seed().number() as u64;
	let mut population = Population::from_sandbox(map, seed, reading, shape, sandbox);
	if let Some(free) = zombie_free {
		population.register_zombie_free(free, ZOMBIE_FREE_SECONDS * ticks_per_second);
	}
	population
}
