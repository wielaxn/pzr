//! The members that register zones, shared by `IsoWorld` and `IsoMetaGrid` (spec/sim/live-start.md LS31): each stores a zone or an entry by name, type and
//! rectangle and answers nothing; `removeZonesForLotDirectory` forgets the zones of one lot directory.

use pz_lua::{ParamType, Return, Value};

use super::state_class::object;
use super::zone_book::{RegisteredZone, WaterFlow, WaterZone, ZoneKind, bounds_of_points};
use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::params::{FLOAT, INT, TEXT};

const TABLE: ParamType = ParamType::LuaTable;
/// The class of the zone objects the registrations answer.
const ZONE_CLASS: &str = "Zone";
/// The arguments of a registration with a rectangle: name, type, x, y, level, width, height.
const RECTANGLE: [ParamType; 7] = [TEXT, TEXT, INT, INT, INT, INT, INT];
/// The same with the properties table the map file gave the zone.
const RECTANGLE_WITH_PROPERTIES: [ParamType; 8] = [TEXT, TEXT, INT, INT, INT, INT, INT, TABLE];
/// The index of the properties table in a registration with a rectangle.
const PROPERTIES_AT: usize = 7;

fn int32(
	c: &Ctx<'_, '_>,
	index: usize,
) -> i32 {
	c.int32(index)
}

fn table_arg(
	c: &Ctx<'_, '_>,
	index: usize,
) -> Option<pz_lua::Table> {
	match c.value_arg(index) {
		Some(Value::Table(table)) => Some(table),
		_ => None,
	}
}

/// Stores the zone a registration with a rectangle describes.
pub fn register_rectangle(
	c: &Ctx<'_, '_>,
	kind: ZoneKind,
	with_properties: bool,
) -> Result<Return, pz_lua::Exception> {
	let zone = RegisteredZone {
		kind,
		name: c.text(0)?.to_owned(),
		type_name: c.text(1)?.to_owned(),
		x: int32(c, 2),
		y: int32(c, 3),
		z: int32(c, 4),
		width: int32(c, 5),
		height: int32(c, 6),
		geometry: None,
		points: Vec::new(),
		properties: with_properties.then(|| table_arg(c, PROPERTIES_AT)).flatten(),
		lot_directory: None,
	};
	Ok(stored_zone(c, zone))
}

/// Keeps the zone and answers the zone object, which the map's Lua tests against nil to see that the registration took.
fn stored_zone(
	c: &Ctx<'_, '_>,
	zone: RegisteredZone,
) -> Return {
	let mut zones = c.host.client().zones.borrow_mut();
	zones.add_zone(zone);
	object(ZONE_CLASS, (zones.zones().len() - 1) as u64)
}

/// The whole numbers of a Lua list, in order, until the first entry that is not a number.
fn numbers_of(list: &pz_lua::Table) -> Vec<i32> {
	(1..)
		.map_while(|at| match list.get(&Value::Number(f64::from(at))) {
			Ok(Value::Number(number)) => Some(number as i32),
			_ => None,
		})
		.collect()
}

/// `registerGeometryZone(name, type, level, geometry, points, properties)`: the rectangle is the box around the points.
pub fn register_geometry(c: &Ctx<'_, '_>) -> Result<Return, pz_lua::Exception> {
	let points = table_arg(c, 4).map(|list| numbers_of(&list)).unwrap_or_default();
	let (x, y, width, height) = bounds_of_points(&points);
	let zone = RegisteredZone {
		kind: ZoneKind::Geometry,
		name: c.text(0)?.to_owned(),
		type_name: c.text(1)?.to_owned(),
		x,
		y,
		z: int32(c, 2),
		width,
		height,
		geometry: Some(c.text(3)?.to_owned()),
		points,
		properties: table_arg(c, 5),
		lot_directory: None,
	};
	Ok(stored_zone(c, zone))
}

/// Adds the registrations that make a zone with a rectangle, shared by the world and the meta grid.
pub fn with_rectangle_registrations(class: ClassBuilder) -> ClassBuilder {
	class
		.method("registerZone", &RECTANGLE, "Zone", |c| {
			register_rectangle(c, ZoneKind::Plain, false)
		})
		.method("registerVehiclesZone", &RECTANGLE_WITH_PROPERTIES, "Zone", |c| {
			register_rectangle(c, ZoneKind::Vehicles, true)
		})
		.method("registerMannequinZone", &RECTANGLE_WITH_PROPERTIES, "Zone", |c| {
			register_rectangle(c, ZoneKind::Mannequin, true)
		})
}

/// Adds the members only the world has: room tones, water, the meta grid and the post-processing calls.
// pzr:dev D254 the zone checks of the world's set-up (`checkVehiclesZones`, `registerNavZones`) leave the stored zones as they are: no zone is dropped and no nav zone is made
pub fn with_world_zone_members(class: ClassBuilder) -> ClassBuilder {
	with_rectangle_registrations(class)
		.method("registerRoomTone", &RECTANGLE_WITH_PROPERTIES, "void", |c| {
			register_rectangle(c, ZoneKind::RoomTone, true)?;
			Ok(Return::Void)
		})
		.method("registerWaterZone", &[FLOAT; 6], "void", |c| {
			let corners = [0, 1, 2, 3, 4, 5].map(|at| c.float32(at));
			c.host.client().zones.borrow_mut().add_water_zone(WaterZone(corners));
			Ok(Return::Void)
		})
		.method("registerWaterFlow", &[FLOAT; 4], "void", |c| {
			let flow = [0, 1, 2, 3].map(|at| c.float32(at));
			c.host.client().zones.borrow_mut().add_water_flow(WaterFlow(flow));
			Ok(Return::Void)
		})
		.method("removeZonesForLotDirectory", &[TEXT], "void", |c| {
			c.host.client().zones.borrow_mut().remove_for_lot_directory(c.text(0)?);
			Ok(Return::Void)
		})
		.method("getMetaGrid", &[], "IsoMetaGrid", |_| Ok(object("IsoMetaGrid", 0)))
		.method("getRandomizedWorldBase", &[], "RandomizedWorldBase", |_| {
			Ok(object("RandomizedWorldBase", 0))
		})
		.method("checkVehiclesZones", &[], "void", |_| Ok(Return::Void))
		.method("registerNavZones", &[], "void", |_| Ok(Return::Void))
}
