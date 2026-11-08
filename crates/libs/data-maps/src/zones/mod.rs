//! Zones of a map folder (spec map-extras.md Z1 to Z11, N1, N2): the zone tables of `objects.lua`,
//! `regions.lua` and `roomtones.lua`, the street files that become `Nav` zones, the geometry of a zone and the
//! zones found at a square.
//!
//! Which zone goes into which of the world's lists is done by shipped Lua on the game's own runtime (Z3); this
//! module has the file readers, the zone shapes and lookups, and the one list the spec fixes by observation:
//! [`plain::plain_zone_list`] (Z4: what experiment E23 shows in the server's plain zone list). The vehicle,
//! animal, mannequin, water, basement, world-generation and room tone lists are not built here.

pub mod files;
pub mod index;
pub mod outline;
pub mod plain;
pub mod streets;
pub mod zone;

pub use files::{ZoneFile, read_zone_file};
pub use index::ZoneIndex;
pub use plain::{LotBounds, plain_zone_list};
pub use streets::{Street, nav_zones, read_streets};
pub use zone::{PropertyValue, Zone, ZoneGeometry};
