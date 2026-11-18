//! The world: squares, chunks, cells, the objects on squares, rooms and buildings, built for a seed from the install's map
//! files and read through the [`WorldView`] trait (design: `docs/design/world.md`).
//!
//! - [`view`]: positions and ids, the borrowed views ([`ChunkRef`], [`SquareRef`], [`ObjectRef`]) and the traits
//!   [`WorldView`] (reading) and [`WorldLoad`] (making chunks). Reading never loads.
//! - [`terrain`]: what a chunk holds (level slabs and one object arena of 12-byte elements per chunk), and [`SquareFlags`], the
//!   facts worked out once from a square's objects.
//! - [`object_state`]: the state of doors, windows, curtains and light switches ([`ObjectState`]), the changes that rules make to it
//!   and the barricade rules.
//! - [`objects`]: the objects a newly created chunk gets from its tile names, with the sprite definitions as the world
//!   changes them ([`objects::TileSprites`]).
//! - [`basements`]: the rules for basements and access stamps: placement for a seed, the buildings placed stamps make, the
//!   stamping into new chunks.
//! - [`edit`]: changing the world: [`edit::WorldEditor`], [`edit::WorldCommands`], the [`edit::ChangeLog`] and the promotion of
//!   objects to entities.
//! - [`tiles`]: the [`TileCatalog`] of sprite names and definitions.
//! - [`roof_floors`]: the floors the game adds on roof levels when a player stands over a room.
//! - [`rooms`]: rooms and buildings with a reverse index.
//! - [`spawn_draw`]: where a new player starts: the `SpawnPoint` option, the draw from the region's list and the safehouse
//!   respawn, over the spawn regions `pz-data-maps` reads.
//! - [`intensity_noise`]: the zombie-free mask, the stored zombie intensity of a chunk kept or cut by seeded cell noise.
//! - [`erosion`]: the erosion setup and how a chunk is dressed when it is made.
//! - [`chunk_window`]: the square of chunks a client keeps loaded around the player: its width for a window size, the chunks a start asks for.
//! - [`build`]: [`WorldBuilder`] and [`WorldRecipe`]; [`WorldMap`] is the world they make. The seed enters here: basement
//!   placement and the access stamps ([`BasementPlan`], [`PlacedBasements`]), and a save read only ([`SaveOverlay`]: its chunk
//!   files replace making those chunks, its placement file replaces drawing the basements).
//! - [`zombie_free`]: the place round a new character's start where no zombie is put for the first seconds.
//! - [`zombie_map`]: the intensity of a chunk through the noise mask, as the zombie population reads it.
//! - [`ecs`]: [`WorldPlugin`], the [`Terrain`] resource, the components of promoted objects and the systems of the World stage.
//! - `fake` (feature `testing`): `FlatWorld`, a hand-built world for tests of the rules that read it.

pub mod ecs;
pub mod logic;
pub mod types;

pub use ecs::plugin::WorldPlugin;
pub use ecs::resources::object_swings::{ObjectSwings, SharedObjectSwings};
pub use ecs::resources::shared_terrain::SharedTerrain;
pub use ecs::resources::terrain::{Terrain, TerrainView};
// The modules keep the paths they had before the split (`pz_world::view::SquarePos`, `pz_world::edit::ListPlace`), so every reader of
// the world reads the same way.
#[cfg(any(test, feature = "testing"))]
pub use logic::fake;
pub use logic::{
	basements, build, chunk_window, edit, erosion, intensity_noise, map, object_highlight, object_state, object_swing, objects, roof_floors,
	rooms, shutoff, spawn_draw, terrain, tiles, view, zombie_free, zombie_map,
};

#[cfg(feature = "build-counter")]
pub use build::builds_made;
pub use build::{
	BasementPlan, BasementSource, PlacedBasements, SaveOverlay, WorldBuildError, WorldBuilder,
	WorldRecipe, read_tile_table,
};
pub use chunk_window::{ChunkWindow, area_of_chunk, grid_width_for_screen};
pub use erosion::{ErosionSetup, ErosionSwitches, SnowGroundNoise, StartDate, tree_picture_prefixes};
#[cfg(any(test, feature = "testing"))]
pub use fake::FlatWorld;
pub use map::WorldMap;
pub use object_state::{
	Barricade, ChangeRefused, DoorFound, DoorLock, DoorSite, DoorSound, DoorSprite, DoorState,
	DoorToggle, DoorToggleFacts, DoorWarning, GarageSide, NO_KEY_NUMBER, StateChange,
	ThumpableToggleFacts, Toggler, WindowFound, WindowSite, WindowSprite, WindowState, WindowToggle,
	WindowToggleFacts, door_at, door_on_edge, door_sprite, flip_one_leaf_edits, is_obstructed,
	other_leaves, other_picture, picture_after_flip, set_window_state_edit, toggle_door, toggle_edits,
	toggle_facts, toggle_thumpable_door, toggle_window, toggle_window_edits, window_at, window_on_edge,
	window_sprite,
};
pub use object_highlight::{HighlightLook, ObjectHighlight, OutlineLook};
pub use object_swing::{ObjectSwing, SwingClips, SwingStart, swing_starts};
pub use objects::ObjectKind;
pub use pz_core::WorldSeed;
pub use pz_data_maps::basements::Placement;
pub use shutoff::{ShutoffDays, ShutoffKind, ShutoffModes};
pub use terrain::{ObjectFlags, SquareFlags};
pub use tiles::{
	EdgeFacts, EdgeWalk, SpriteFacts, StairsFacing, StairsPart, StairsTile, TileCatalog, WalkFacts,
};
pub use zombie_free::{SpawnRemoval, ZOMBIE_FREE_MARGIN_SQUARES, ZombieFreePlace};
pub use view::{
	BuildingId, CellInfo, CellPos, CellRect, ChunkIter, ChunkPos, ChunkRef, ErosionStatus, Level,
	LoadReport, LocalPos, ObjectRef, ObjectState, ReleaseReport, RoomId, SpriteId, SquareArea,
	SquarePos, SquareRef, WorldLoad, WorldRevision, WorldSetup, WorldView,
};
