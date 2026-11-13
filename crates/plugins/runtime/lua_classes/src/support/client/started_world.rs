//! The world the loading screen's build made, kept for the steps after it (spec/sim/live-start.md LS7, LS8, LS14): the map with the chunks of the
//! window made, where the player starts, the window itself and the clock at the start. The Lua classes read it (`IsoChunkMap`); the program that runs
//! the game takes it out of the client state (`ClientState::take_started_world`) and makes its simulation resources from it. The map moves there and is
//! never copied: it is the one world of the game.

use pz_climate::WorldClock;
use pz_options::SandboxVariables;
use pz_world::{ChunkPos, ChunkWindow, WorldMap, ZombieFreePlace};

/// The square a new character is placed on (`getWorld():getLuaPosX/Y/Z` after `OnInitWorld`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StartPlace {
	pub x: i32,
	pub y: i32,
	pub z: i32,
}

impl StartPlace {
	/// The place the Lua wrote with `setLuaPosX/Y/Z`.
	pub fn from_position([x, y, z]: [f32; 3]) -> StartPlace {
		StartPlace {
			x: x.floor() as i32,
			y: y.floor() as i32,
			z: z.floor() as i32,
		}
	}

	/// The chunk the place is in: the centre of the window.
	pub fn chunk(&self) -> ChunkPos {
		ChunkWindow::around_square(self.x, self.y, 1).centre()
	}
}

/// What the build leaves behind.
pub struct StartedWorld {
	/// The world built for the game's maps and seed, with the chunks of `chunks` made.
	pub map: WorldMap,
	pub place: StartPlace,
	/// The square of chunks asked for around the start.
	pub window: ChunkWindow,
	/// The chunks of the window that exist in the map's bounds, in the order they were requested (x outer, y inner); each one is made in `map`.
	pub chunks: Vec<ChunkPos>,
	/// The clock as the sandbox start values set it, at night 0.
	pub clock: WorldClock,
	/// The sandbox values the game was set up with (the screens' choice, with the new-game default of the program): the options the rules of the
	/// simulation read, the population's first.
	pub sandbox: SandboxVariables,
	/// The place round the start where no zombie is put for the first seconds (live-start LS11), once the character step has registered it; none when
	/// the start is outside any building or the option allows zombies everywhere.
	pub zombie_free: Option<ZombieFreePlace>,
}
