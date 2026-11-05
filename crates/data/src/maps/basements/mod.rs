//! Basements and their access stamps (spec map-extras.md B1 to B10): the stamp files, the definitions of
//! `basements.lua`, the choices a spawn location offers, the placements of a new world (exact for a seed text:
//! a save keeps its own list), the saved placement file and how a placed stamp becomes buildings.

pub mod chunk;
pub mod definitions;
pub mod locations;
pub mod merge;
pub mod placement;
pub mod save;
pub mod stamp;
pub mod world;

pub use chunk::{StampTiles, stamp_chunk};
pub use definitions::{BasementDefinition, DefinitionSet, StairDirection, read_definitions};
pub use locations::{SpawnLocation, spawn_locations};
pub use merge::{StampBuilding, building_of_placement};
pub use placement::{
	Catalog, Placement, access_placement, basement_placement, choices_for, place_all, place_world,
};
pub use save::{
	SavedBasements, SavedBuilding, SavedRoom, read_saved_basements, write_saved_basements,
};
pub use stamp::{Stamp, read_stamp};
pub use world::{PlacedBuildings, place_buildings};
