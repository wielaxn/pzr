//! The plain zone list (spec map-extras.md Z3, Z4, Z5, Z11): the zones of the folder's tables that the server
//! keeps in its ordinary zone list, then the street zones.
//!
//! Registration into the world's lists is done by shipped Lua. What this module fixes is what experiment E23
//! shows in the plain list (Z4): the entries of `objects.lua` and `regions.lua` whose type is not one of the
//! types left out, and not one of the types that have a list of their own, in file order, `regions.lua` after
//! `objects.lua`, then the street zones. The vehicle, animal, mannequin, water, basement, world-generation and
//! room tone lists, and the cutting of earlier folders' zones (Z9), wait for the Lua runtime.

use super::zone::Zone;
use crate::maps::grid::CELL_SQUARES;

/// Z4: types the zone Lua does not register (forest, town and farm zones come from the biome images, street
/// zones from the street file).
const UNREGISTERED_TYPES: [&str; 8] = [
	"Vegitation",
	"DeepForest",
	"Forest",
	"TownZone",
	"Farm",
	"FarmLand",
	"TrailerPark",
	"Nav",
];
/// Z4, Z7, Z8, B5, Z11: types kept in lists of their own (vehicle, animal, mannequin, water, basement,
/// world-generation and room tone zones).
const SEPARATE_LIST_TYPES: [&str; 9] = [
	"Vehicle",
	"ParkingStall",
	"Animal",
	"Mannequin",
	"WaterFlow",
	"WaterZone",
	"Basement",
	"WorldGen",
	"RoomTone",
];
/// Z5: how far outside the lot cells a zone may reach, the levels allowed and the largest size.
const MARGIN_SQUARES: i64 = 100;
const LOWEST_ZONE_LEVEL: i32 = -32;
const HIGHEST_ZONE_LEVEL: i32 = 31;
const LARGEST_ZONE_SIDE: i32 = 1202;

/// The corners of the map's lot cells in squares (Z5): the lowest corner of the lowest cell and the far corner of
/// the highest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LotBounds {
	pub min_x: i32,
	pub min_y: i32,
	pub max_x: i32,
	pub max_y: i32,
}

impl LotBounds {
	/// The bounds of a set of cells; `None` for no cells.
	pub fn of_cells(cells: impl IntoIterator<Item = (i32, i32)>) -> Option<LotBounds> {
		cells.into_iter().fold(None, |bounds, (cx, cy)| {
			let (low_x, low_y) = (
				cx.saturating_mul(CELL_SQUARES),
				cy.saturating_mul(CELL_SQUARES),
			);
			let (high_x, high_y) = (
				low_x.saturating_add(CELL_SQUARES),
				low_y.saturating_add(CELL_SQUARES),
			);
			Some(match bounds {
				None => LotBounds {
					min_x: low_x,
					min_y: low_y,
					max_x: high_x,
					max_y: high_y,
				},
				Some(b) => LotBounds {
					min_x: b.min_x.min(low_x),
					min_y: b.min_y.min(low_y),
					max_x: b.max_x.max(high_x),
					max_y: b.max_y.max(high_y),
				},
			})
		})
	}
}

/// The plain zone list and the zones refused on the way in.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlainZones {
	pub zones: Vec<Zone>,
	/// One line per refused zone, in the form the server logs it (Z5).
	pub refused: Vec<String>,
}

/// Z4: whether an entry of `objects.lua` or `regions.lua` goes to the plain list.
pub fn is_plain_type(kind: &str) -> bool {
	!UNREGISTERED_TYPES.contains(&kind) && !SEPARATE_LIST_TYPES.contains(&kind)
}

/// Z5: why a zone is refused, when it is. Zones without bounds (polygons, polylines without a width) are not
/// checked; a zone is checked against the lot bounds only when there are cells.
pub fn refusal_of(zone: &Zone, lot: Option<LotBounds>) -> Option<String> {
	if !zone.has_bounds() {
		return None;
	}
	let outside_lot = lot.is_some_and(|lot| {
		i64::from(zone.x) < i64::from(lot.min_x) - MARGIN_SQUARES
			|| i64::from(zone.y) < i64::from(lot.min_y) - MARGIN_SQUARES
			|| i64::from(zone.x) + i64::from(zone.width) > i64::from(lot.max_x) + MARGIN_SQUARES
			|| i64::from(zone.y) + i64::from(zone.height) > i64::from(lot.max_y) + MARGIN_SQUARES
	});
	let bad_level = !(LOWEST_ZONE_LEVEL..=HIGHEST_ZONE_LEVEL).contains(&zone.z);
	let too_big = zone.width > LARGEST_ZONE_SIDE || zone.height > LARGEST_ZONE_SIDE;
	(outside_lot || bad_level || too_big).then(|| {
		format!(
			"not adding suspicious zone \"{}\" \"{}\" {},{},{} {}x{}",
			zone.name, zone.kind, zone.x, zone.y, zone.z, zone.width, zone.height
		)
	})
}

/// Z3, Z4, Z5: the plain list from a folder's `objects.lua` zones, its `regions.lua` zones and its street zones.
pub fn plain_zone_list(
	objects: &[Zone],
	regions: &[Zone],
	streets: &[Zone],
	lot: Option<LotBounds>,
) -> PlainZones {
	let mut list = PlainZones::default();
	let candidates = objects
		.iter()
		.chain(regions)
		.filter(|zone| is_plain_type(&zone.kind))
		.chain(streets);
	for zone in candidates {
		match refusal_of(zone, lot) {
			Some(line) => list.refused.push(line),
			None => list.zones.push(zone.clone()),
		}
	}
	list
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::maps::zones::zone::ZoneGeometry;

	fn rect(kind: &str, x: i32, y: i32, w: i32, h: i32) -> Zone {
		Zone::rectangle("n", kind, (x, y, 0), (w, h))
	}

	#[test]
	fn the_plain_list_keeps_file_order_objects_then_regions_then_streets() {
		let objects = [
			rect("Vegitation", 0, 0, 5, 5),
			rect("Ranch", 10, 10, 5, 5),
			rect("Basement", 1, 1, 1, 1),
			rect("", 3, 3, 1, 1),
		];
		let regions = [
			rect("Region", 0, 0, 100, 100),
			rect("Mannequin", 5, 5, 1, 1),
		];
		let streets = [rect("Nav", 20, 20, 8, 30)];
		let list = plain_zone_list(&objects, &regions, &streets, None);
		let kinds: Vec<_> = list.zones.iter().map(|z| z.kind.as_str()).collect();
		assert_eq!(kinds, ["Ranch", "", "Region", "Nav"]);
		assert!(list.refused.is_empty());
	}

	#[test]
	fn a_zone_that_is_too_big_or_too_far_out_or_on_a_bad_level_is_refused_with_the_logged_text() {
		let lot = LotBounds::of_cells([(0, 0), (1, 1)]);
		let big = Zone::rectangle("", "Nav", (8343, 100, 0), (2244, 18));
		let far = rect("Ranch", -200, 0, 5, 5);
		let deep = Zone::rectangle("x", "Ranch", (0, 0, 40), (5, 5));
		let fine = rect("Ranch", -100, 0, 5, 5);
		let list = plain_zone_list(&[far, deep, fine], &[], &[big], lot);
		assert_eq!(list.zones.len(), 1);
		assert_eq!(list.refused.len(), 3);
		assert_eq!(
			list.refused[2],
			"not adding suspicious zone \"\" \"Nav\" 8343,100,0 2244x18"
		);
	}

	#[test]
	fn zones_without_bounds_are_not_checked_for_size() {
		let polygon = Zone::with_geometry(
			"p",
			"Ranch",
			0,
			ZoneGeometry::Polygon {
				points: vec![0.0, 0.0, 9000.0, 0.0, 0.0, 9000.0],
			},
		);
		assert_eq!(refusal_of(&polygon, LotBounds::of_cells([(0, 0)])), None);
	}

	#[test]
	fn lot_bounds_cover_the_lowest_and_the_far_corner_of_the_cells() {
		let bounds = LotBounds::of_cells([(2, 3), (0, 5)]).unwrap();
		assert_eq!(
			bounds,
			LotBounds {
				min_x: 0,
				min_y: 768,
				max_x: 768,
				max_y: 1536
			}
		);
		assert_eq!(LotBounds::of_cells([]), None);
	}
}
