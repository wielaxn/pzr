//! The steps of the world build behind the loading screen, in the order of spec/sim/live-start.md LS7 and LS12. One step runs in each frame of the screen.

/// One step of the build.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildStep {
	/// `OnClimateManagerInit`: the climate manager is made (LS7 step 1).
	ClimateManager,
	/// The three distribution events: the item tables are merged by the Lua (step 3).
	DistributionTables,
	/// `OnInitWorld`: the start place is chosen by the Lua (step 3, LS5).
	InitWorld,
	/// The sandbox options are loaded from the Lua table the screens filled (step 4).
	Sandbox,
	/// The tile definitions are read; `OnLoadedTileDefinitions` (step 5).
	TileDefinitions,
	/// The text templates, the recorded media, the radio scripts and the global mod data (steps 5, 6).
	Templates,
	/// The clock is set from the sandbox start values (step 6).
	Clock,
	/// Erosion starts, `OnInitSeasons`; the map's world is built from here on (step 6).
	// pzr:dev D263 the weather periods the climate set-up draws here are not made, so no `OnWeatherPeriodStop` or `OnWeatherPeriodStart` fires
	Seasons,
	/// `OnLoadMapZones`: the Lua registers the map's zones (step 7).
	MapZones,
	/// The map is ready: `OnLoadedMapZones`, the spawn regions are loaded again (step 7).
	MapZonesLoaded,
	/// The start place is read and the chunk window is made (steps 8, 9).
	ChunkWindow,
	/// `OnPostMapLoad(cell, chunkX, chunkY)` (step 9).
	PostMapLoad,
	/// `OnNewGame` of a new game (step 10).
	NewCharacter,
	/// `OnGameTimeLoaded` (step 12).
	GameTime,
	/// The global object systems start (step 12).
	GlobalObjects,
	/// `OnSave` of a new game's first save (step 12).
	FirstSave,
}

/// The order the steps run in.
pub const BUILD_ORDER: [BuildStep; 16] = [
	BuildStep::ClimateManager,
	BuildStep::DistributionTables,
	BuildStep::InitWorld,
	BuildStep::Sandbox,
	BuildStep::TileDefinitions,
	BuildStep::Templates,
	BuildStep::Clock,
	BuildStep::Seasons,
	BuildStep::MapZones,
	BuildStep::MapZonesLoaded,
	BuildStep::ChunkWindow,
	BuildStep::PostMapLoad,
	BuildStep::NewCharacter,
	BuildStep::GameTime,
	BuildStep::GlobalObjects,
	BuildStep::FirstSave,
];
