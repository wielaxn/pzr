//! Vehicles, parts, physics and seating.
//!
//! So far: where along a vehicle a character can crawl in ([`logic::crawl`]), worked out from a vehicle script that `pz-data-vehicles`
//! has read. The crate has nothing else, and no rule of it runs per tick (the Vehicles stage is empty), so there is
//! no plugin value yet: it arrives with the first rule that does (the physics plugin).

pub mod logic;

pub use logic::crawl;
