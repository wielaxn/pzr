//! The zones the map's Lua registers while the world loads (spec/sim/live-start.md LS31): vehicle zones, room tones, mannequin zones, the zones of the
//! world generator, the free-standing zones and the zones with a geometry, each kept by its name, its type and its rectangle, and the water zones and flows.
//!
//! The population, vehicle and loot rules read these tables, so a registration stores the zone and answers nothing.

use pz_lua::Table;

/// Which call registered a zone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZoneKind {
	/// `registerZone`: a plain named zone.
	Plain,
	/// `registerVehiclesZone`.
	Vehicles,
	/// `registerRoomTone`.
	RoomTone,
	/// `registerMannequinZone`.
	Mannequin,
	/// `registerWorldGenZone`.
	WorldGen,
	/// `registerGeometryZone`: the rectangle is the box around the points.
	Geometry,
}

/// One registered zone: its names, its rectangle on one level and the properties table the map file gave it.
#[derive(Clone)]
pub struct RegisteredZone {
	pub kind: ZoneKind,
	pub name: String,
	pub type_name: String,
	pub x: i32,
	pub y: i32,
	pub z: i32,
	pub width: i32,
	pub height: i32,
	/// The geometry's own name and points for a zone made by `registerGeometryZone`.
	pub geometry: Option<String>,
	pub points: Vec<i32>,
	pub properties: Option<Table>,
	/// The lot directory whose map file the zone came from; none for a zone a Lua file registered.
	pub lot_directory: Option<String>,
}

/// A water zone: the two corners and the two numbers the map's water file gives it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WaterZone(pub [f32; 6]);

/// A water flow: where it is, its direction and its speed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WaterFlow(pub [f32; 4]);

/// Everything registered so far.
#[derive(Clone, Default)]
pub struct ZoneBook {
	zones: Vec<RegisteredZone>,
	water_zones: Vec<WaterZone>,
	water_flows: Vec<WaterFlow>,
}

impl ZoneBook {
	pub fn add_zone(
		&mut self,
		zone: RegisteredZone,
	) {
		self.zones.push(zone);
	}

	pub fn add_water_zone(
		&mut self,
		zone: WaterZone,
	) {
		self.water_zones.push(zone);
	}

	pub fn add_water_flow(
		&mut self,
		flow: WaterFlow,
	) {
		self.water_flows.push(flow);
	}

	/// Every zone, in the order registered.
	pub fn zones(&self) -> &[RegisteredZone] {
		&self.zones
	}

	/// How many zones one call registered.
	pub fn count(
		&self,
		kind: ZoneKind,
	) -> usize {
		self.zones.iter().filter(|zone| zone.kind == kind).count()
	}

	pub fn water_zones(&self) -> &[WaterZone] {
		&self.water_zones
	}

	pub fn water_flows(&self) -> &[WaterFlow] {
		&self.water_flows
	}

	/// Forgets the zones that came from one lot directory's map file.
	pub fn remove_for_lot_directory(
		&mut self,
		directory: &str,
	) {
		self.zones.retain(|zone| zone.lot_directory.as_deref() != Some(directory));
	}
}

/// The rectangle around a list of points given as x and y in turn: its corner, width and height; all zero for no points.
pub fn bounds_of_points(points: &[i32]) -> (i32, i32, i32, i32) {
	let xs = points.iter().step_by(2);
	let ys = points.iter().skip(1).step_by(2);
	let (Some(&min_x), Some(&max_x)) = (xs.clone().min(), xs.max()) else {
		return (0, 0, 0, 0);
	};
	let (Some(&min_y), Some(&max_y)) = (ys.clone().min(), ys.max()) else {
		return (0, 0, 0, 0);
	};
	(min_x, min_y, max_x - min_x, max_y - min_y)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn zone(
		kind: ZoneKind,
		directory: Option<&str>,
	) -> RegisteredZone {
		RegisteredZone {
			kind,
			name: "n".to_owned(),
			type_name: "t".to_owned(),
			x: 1,
			y: 2,
			z: 0,
			width: 3,
			height: 4,
			geometry: None,
			points: Vec::new(),
			properties: None,
			lot_directory: directory.map(str::to_owned),
		}
	}

	#[test]
	fn zones_are_counted_by_the_call_that_registered_them() {
		let mut book = ZoneBook::default();
		book.add_zone(zone(ZoneKind::Vehicles, None));
		book.add_zone(zone(ZoneKind::Vehicles, None));
		book.add_zone(zone(ZoneKind::RoomTone, None));
		assert_eq!(book.count(ZoneKind::Vehicles), 2);
		assert_eq!(book.count(ZoneKind::RoomTone), 1);
		assert_eq!(book.count(ZoneKind::Mannequin), 0);
	}

	#[test]
	fn removing_a_lot_directory_keeps_the_zones_of_the_others() {
		let mut book = ZoneBook::default();
		book.add_zone(zone(ZoneKind::Plain, Some("A")));
		book.add_zone(zone(ZoneKind::Plain, Some("B")));
		book.add_zone(zone(ZoneKind::Plain, None));
		book.remove_for_lot_directory("A");
		assert_eq!(book.zones().len(), 2);
		assert!(book.zones().iter().all(|zone| zone.lot_directory.as_deref() != Some("A")));
	}

	#[test]
	fn the_box_around_points_runs_from_the_smallest_to_the_largest() {
		assert_eq!(bounds_of_points(&[10, 20, 30, 5, 12, 40]), (10, 5, 20, 35));
		assert_eq!(bounds_of_points(&[]), (0, 0, 0, 0));
	}
}
