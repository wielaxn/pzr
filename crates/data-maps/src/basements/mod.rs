//! Basements and their access stamps, as far as files go (spec map-extras.md B1, B2, B9): the stamp files, the
//! definitions of `basements.lua`, the choices a spawn location offers and the saved placement file. The rules that
//! use them (where a new world places basements, the buildings a placed stamp makes, the stamping into new chunks,
//! B6 to B8) are in `pz-world`.

pub mod definitions;
pub mod locations;
pub mod save;
pub mod stamp;

pub use definitions::{BasementDefinition, DefinitionSet, StairDirection, read_definitions};
pub use locations::{SpawnLocation, spawn_locations};
pub use save::{
	Placement, SavedBasements, SavedBuilding, SavedRoom, read_saved_basements,
	write_saved_basements,
};
pub use stamp::{Stamp, read_stamp};
