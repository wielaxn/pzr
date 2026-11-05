//! Zones found at a square (spec map-extras.md Z6): each zone with bounds belongs to every chunk it overlaps on
//! its own level, and a lookup tests the shape of the zones of the square's chunk.

use std::collections::HashMap;

use super::zone::Zone;
use crate::maps::grid::{CHUNK_SQUARES, chunk_of};

/// Z6: the types `zone_at` prefers over any other zone at a square.
const PREFERRED_TYPES: [&str; 8] = [
	"DeepForest",
	"Farm",
	"FarmLand",
	"Forest",
	"Vegitation",
	"Nav",
	"TownZone",
	"TrailerPark",
];

/// A list of zones with the chunks they overlap.
#[derive(Debug, Clone)]
pub struct ZoneIndex<'a> {
	zones: &'a [Zone],
	by_chunk: HashMap<(i32, i32), Vec<usize>>,
}

impl<'a> ZoneIndex<'a> {
	/// Indexes the zones in list order. Zones without bounds (Z7) are in no chunk.
	pub fn new(zones: &'a [Zone]) -> ZoneIndex<'a> {
		let mut by_chunk: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
		for (position, zone) in zones.iter().enumerate() {
			if !zone.has_bounds() || zone.width < 1 || zone.height < 1 {
				continue;
			}
			let last_x = zone.x.saturating_add(zone.width - 1);
			let last_y = zone.y.saturating_add(zone.height - 1);
			for chunk_x in chunk_of(zone.x)..=chunk_of(last_x) {
				for chunk_y in chunk_of(zone.y)..=chunk_of(last_y) {
					by_chunk
						.entry((chunk_x, chunk_y))
						.or_default()
						.push(position);
				}
			}
		}
		ZoneIndex { zones, by_chunk }
	}

	/// Z6: the zones holding the square (x, y) of level `z`, oldest first.
	pub fn zones_at(&self, x: i32, y: i32, z: i32) -> Vec<&'a Zone> {
		let chunk = (chunk_of(x), chunk_of(y));
		let Some(candidates) = self.by_chunk.get(&chunk) else {
			return Vec::new();
		};
		candidates
			.iter()
			.map(|&position| &self.zones[position])
			.filter(|zone| zone.holds_square(x, y, z))
			.collect()
	}

	/// Z6: the newest zone at the square of a preferred type, else the newest zone there.
	pub fn zone_at(&self, x: i32, y: i32, z: i32) -> Option<&'a Zone> {
		let held = self.zones_at(x, y, z);
		held.iter()
			.rev()
			.find(|zone| PREFERRED_TYPES.contains(&zone.kind.as_str()))
			.or_else(|| held.last())
			.copied()
	}
}

/// The squares in a chunk side, for callers that walk a chunk.
pub const SQUARES_PER_CHUNK_SIDE: i32 = CHUNK_SQUARES;

#[cfg(test)]
mod tests {
	use super::*;
	use crate::maps::zones::zone::ZoneGeometry;

	fn rect(kind: &str, x: i32, y: i32, z: i32, w: i32, h: i32) -> Zone {
		Zone::rectangle(kind, kind, (x, y, z), (w, h))
	}

	#[test]
	fn a_rectangle_holds_its_squares_on_its_own_level_only() {
		let zones = [rect("Ranch", 10, 10, 0, 5, 5)];
		let index = ZoneIndex::new(&zones);
		assert_eq!(index.zones_at(10, 10, 0).len(), 1);
		assert_eq!(index.zones_at(14, 14, 0).len(), 1);
		assert!(index.zones_at(15, 10, 0).is_empty());
		assert!(index.zones_at(9, 10, 0).is_empty());
		assert!(index.zones_at(10, 10, 1).is_empty());
	}

	#[test]
	fn a_zone_over_several_chunks_is_found_in_each() {
		let zones = [rect("Region", -20, -20, 0, 100, 100)];
		let index = ZoneIndex::new(&zones);
		assert_eq!(index.zones_at(-20, -20, 0).len(), 1);
		assert_eq!(index.zones_at(79, 79, 0).len(), 1);
	}

	#[test]
	fn polygons_and_unwidened_polylines_hold_no_square() {
		let polygon = Zone::with_geometry(
			"p",
			"Ranch",
			0,
			ZoneGeometry::Polygon {
				points: vec![0.0, 0.0, 9.0, 0.0, 0.0, 9.0],
			},
		);
		let line = Zone::with_geometry(
			"l",
			"Animal",
			0,
			ZoneGeometry::Polyline {
				points: vec![0.0, 0.0, 9.0, 0.0],
				line_width: None,
			},
		);
		let zones = [polygon, line];
		let index = ZoneIndex::new(&zones);
		assert!(index.zones_at(1, 0, 0).is_empty());
	}

	#[test]
	fn a_widened_polyline_holds_the_squares_inside_its_outline() {
		let line = Zone::with_geometry(
			"l",
			"Nav",
			0,
			ZoneGeometry::Polyline {
				points: vec![0.0, 10.0, 40.0, 10.0],
				line_width: Some(4),
			},
		);
		let zones = [line];
		let index = ZoneIndex::new(&zones);
		assert_eq!(index.zones_at(20, 10, 0).len(), 1);
		assert!(index.zones_at(20, 20, 0).is_empty());
	}

	#[test]
	fn the_preferred_types_win_over_newer_zones_of_other_types() {
		let zones = [
			rect("Vegitation", 0, 0, 0, 8, 8),
			rect("Ranch", 0, 0, 0, 8, 8),
		];
		let index = ZoneIndex::new(&zones);
		assert_eq!(index.zone_at(1, 1, 0).unwrap().kind, "Vegitation");
		let zones = [rect("Ranch", 0, 0, 0, 8, 8), rect("Region", 0, 0, 0, 8, 8)];
		assert_eq!(
			ZoneIndex::new(&zones).zone_at(1, 1, 0).unwrap().kind,
			"Region"
		);
		assert!(ZoneIndex::new(&zones).zone_at(100, 1, 0).is_none());
	}

	#[test]
	fn empty_and_degenerate_zones_are_harmless() {
		let zones = [
			rect("A", 0, 0, 0, 0, 0),
			rect("B", i32::MAX - 1, 0, 0, 5, 5),
		];
		let index = ZoneIndex::new(&zones);
		assert!(index.zones_at(0, 0, 0).is_empty());
	}
}
