//! The rules for basements and their access stamps (spec map-extras.md B6 to B8): where a new world places them
//! ([`placement`]), the buildings a placed stamp makes in the meta grid ([`merge`], [`buildings`]) and how a placed stamp
//! is written into a chunk made for the first time ([`stamping`]).
//!
//! The files these rules read (stamps, definitions, locations, the saved placement file) are read by `pz-data-maps`; the glue
//! that runs the rules for a world's seed is [`crate::build`].

pub mod buildings;
pub mod merge;
pub mod placement;
pub mod stamping;

pub use buildings::{PlacedBuildings, place_buildings};
pub use merge::{StampBuilding, building_of_placement};
pub use placement::{
	Catalog, access_placement, basement_placement, choices_for, place_all, place_world,
};
pub use stamping::{StampTiles, stamp_chunk};
