//! What an action asks of a square: putting an item on its floor and taking it off, the weight lying there, and the questions about its floor, its
//! walls and its stairs (spec: sim/timed-actions.md TA36, TA37, TA44, TA45 and "Engine surface").
//!
//! The Lua's squares are the cell's stand-ins (free ground, nothing built on it): the questions about the building answer for open ground.

use pz_items::environment::EmptySuffix;
use pz_items::inventory::{FloorPlacement, FloorSpecial, ItemId};
use pz_lua::{Exception, ParamType, Return};
use pz_world::{SquarePos, WorldView};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::dead_body_members::static_moving_objects;
use crate::support::floor_members::floor_square;
use crate::support::host::fail;
use crate::support::item_creation::make_item_from_text;
use crate::support::item_lists::item_or_nil;
use crate::support::map_reach::{is_blocked_to, is_window_to};
use crate::support::map_squares::{SquareBody, body_of, position_of};
use crate::support::params::{BOOLEAN, FLOAT, INT, TEXT, class, nothing};
use crate::support::square_flag_members::square_flag_members;
use crate::support::square_neighbor_members::square_neighbor_members;
use crate::support::square_objects::objects_list;
use crate::support::target::{Square, Target};

/// Adds the floor and the building questions to `IsoGridSquare`.
pub fn square_members(b: ClassBuilder) -> ClassBuilder {
	let b = floor_items(b);
	let b = ground_questions(b);
	let b = reach_questions(b);
	let b = distance_questions(b);
	let b = square_neighbor_members(b);
	square_flag_members(b)
}

/// How far the middle of a square is from its corner.
const SQUARE_MIDDLE: f64 = 0.5;

/// `DistToProper`: from a square to another square the flat distance between their coordinates; from a square to a character the flat distance from the
/// middle of the square to the character (measured on characters standing in the middle of their squares, `inv_dist_proper`). The stock has no form that
/// takes a map object.
fn distance_questions(b: ClassBuilder) -> ClassBuilder {
	b.method("DistToProper", &[ParamType::Object], "float", |c| {
		let square = this_square(c)?;
		match c.target_arg(0)? {
			None => Ok(Return::Float(0.0)),
			Some(Target::Square(other)) => Ok(Return::Float(distance_between(square, other))),
			Some(mover @ (Target::Player(_) | Target::Zombie(_))) => {
				let place = c.host.position(mover);
				let across = f64::from(square.x) + SQUARE_MIDDLE - place[0];
				let along = f64::from(square.y) + SQUARE_MIDDLE - place[1];
				Ok(Return::Float(across.hypot(along) as f32))
			}
			Some(_) => Err(fail("No implementation found for function: DistToProper")),
		}
	})
}

fn distance_between(
	from: Square,
	to: Square,
) -> f32 {
	f64::from(from.x - to.x).hypot(f64::from(from.y - to.y)) as f32
}

fn this_square(c: &Ctx<'_, '_>) -> Result<Square, Exception> {
	match c.this()? {
		Target::Square(square) => Ok(square),
		_ => Err(fail("not a square")),
	}
}

fn square_arg(
	c: &Ctx<'_, '_>,
	index: usize,
) -> Result<Square, Exception> {
	match c.target_arg(index)? {
		Some(Target::Square(square)) => Ok(square),
		_ => Err(fail(format!("argument {} is not a square", index + 1))),
	}
}

/// The items on the floor.
fn floor_items(b: ClassBuilder) -> ClassBuilder {
	let item = class("InventoryItem");
	b.method(
		"AddWorldInventoryItem",
		&[item.clone(), FLOAT, FLOAT, FLOAT],
		"InventoryItem",
		add_item,
	)
	.method(
		"AddWorldInventoryItem",
		&[item, FLOAT, FLOAT, FLOAT, BOOLEAN],
		"InventoryItem",
		add_item,
	)
	.method(
		"AddWorldInventoryItem",
		&[TEXT, FLOAT, FLOAT, FLOAT],
		"InventoryItem",
		add_item_of_type,
	)
	.method(
		"AddWorldInventoryItem",
		&[TEXT, FLOAT, FLOAT, FLOAT, BOOLEAN],
		"InventoryItem",
		add_item_of_type,
	)
	.method("getGenerator", &[], "IsoGenerator", |c| {
		let square = floor_square(this_square(c)?);
		let generator = c.host.world()?.items().generator_on(square);
		// pzr:dev D431 the generator a generator item makes on a square is the world item object that lies there: no generator object exists yet
		match generator {
			Some(item) => {
				let world = c.host.world()?;
				Ok(c.host.object(&world, Target::WorldItem(item)))
			}
			None => Ok(Return::Null),
		}
	})
	.method("removeWorldObject", &[ParamType::Object], "void", |c| {
		if let Some(Target::WorldItem(item)) = c.target_arg(0)? {
			c.host.world_mut()?.items_mut().remove_from_floor(item);
		}
		nothing()
	})
	.method("getTotalWeightOfItemsOnFloor", &[], "float", |c| {
		let square = floor_square(this_square(c)?);
		let world = c.host.world()?;
		let items = world.items();
		let total = items
			.floor_items(square)
			.iter()
			.map(|lying| items.unequipped_weight(lying.item))
			.sum::<f32>();
		Ok(Return::Float(total))
	})
	.method("getObjects", &[], "ArrayList", |c| objects_list(c, this_square(c)?))
	// pzr:dev D624 a square has no properties: the container it answers is empty, so every flag test on it is false (open ground, D405)
	.method("getProperties", &[], "PropertyContainer", |_| {
		Ok(crate::support::client::state_class::object("PropertyContainer", NO_SPRITE))
	})
	.method("getStaticMovingObjects", &[], "ArrayList", |c| {
		static_moving_objects(c, this_square(c)?)
	})
	// pzr:dev D436 no vehicle has a container on any square yet, so the square has no vehicle container
	.method("getVehicleContainer", &[], "BaseVehicle", |_| Ok(Return::Null))
	// pzr:dev D404 adding a special object to a square does nothing: a door, window or curtain a script makes is not put into the square's list
	.method("AddSpecialObject", &[ParamType::Object, INT], "void", |_| nothing())
	.method("RecalcProperties", &[], "void", |_| nothing())
	.method("RecalcAllWithNeighbours", &[BOOLEAN], "void", |_| nothing())
	// pzr:dev D402 a removed floor item is not announced to a network (single player has no one to tell)
	.method("transmitRemoveItemFromSquare", &[ParamType::Object], "void", |_| nothing())
}

/// `AddWorldInventoryItem(item, x, y, z)`: the item lies on this square at the offsets and height; it comes back (WC15).
fn add_item(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	let item = c.item_arg(0)?;
	let special = special_item_kind(c, item)?;
	put_on_floor(c, item, special)
}

/// `AddWorldInventoryItem(type, x, y, z)`: the item is made from its script and lies on this square; it comes back. The text form makes a plain
/// item whatever the type (WC15).
fn add_item_of_type(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	match make_item_from_text(c, c.text(0)?, EmptySuffix::NotAllowed)? {
		Some(item) => put_on_floor(c, item, FloorSpecial::Plain),
		None => Ok(Return::Null),
	}
}

fn put_on_floor(
	c: &Ctx<'_, '_>,
	item: ItemId,
	special: FloorSpecial,
) -> Result<Return, Exception> {
	let square = this_square(c)?;
	{
		let mut world = c.host.world_mut()?;
		let drop_time = world.clock().age_hours();
		let placement = FloorPlacement {
			special,
			..FloorPlacement::at(c.float32(1), c.float32(2), c.float32(3), drop_time)
		};
		world.items_mut().place_on_floor_with(floor_square(square), item, placement);
	}
	item_or_nil(c, Some(item))
}

/// WC15: a generator item becomes a generator on the square and a corpse item a dead body: the script's tag and category say which.
// pzr:dev D442 a corpse item on a floor lies there as a world item object that lists and picks up: no dead body is made from it
fn special_item_kind(
	c: &Ctx<'_, '_>,
	item: ItemId,
) -> Result<FloorSpecial, Exception> {
	let world = c.host.world()?;
	let items = world.items();
	let facts = items.item(item).facts();
	Ok(if facts.has_tag(GENERATOR_TAG) {
		FloorSpecial::Generator
	} else if facts.display_category() == CORPSE_CATEGORY {
		FloorSpecial::Corpse
	} else {
		FloorSpecial::Plain
	})
}

/// The tag of the generator items and the display category of the corpse items in the item scripts.
const GENERATOR_TAG: &str = "base:generator";
const CORPSE_CATEGORY: &str = "Corpse";

/// The floor and what stands on it. With the map given, the answers are the map's (a floor tile, a solid object, a solid-transparent piece of furniture);
/// stairs and the apparent height of a sloped floor stay those of open ground.
// pzr:dev D405 the stairs questions of the Lua's squares always answer for open ground, and with no map given to the host every square is open ground: the floor is solid and level, nothing is solid, blocked or a window
fn ground_questions(b: ClassBuilder) -> ClassBuilder {
	b.method("TreatAsSolidFloor", &[], "boolean", |c| {
		Ok(Return::Bool(body_of_this(c)?.is_none_or(|body| body.solid_floor)))
	})
	.method("isSolid", &[], "boolean", |c| {
		Ok(Return::Bool(body_of_this(c)?.is_some_and(|body| body.solid)))
	})
	.method("isSolidTrans", &[], "boolean", |c| {
		Ok(Return::Bool(body_of_this(c)?.is_some_and(|body| body.solid_trans)))
	})
	// pzr:dev D657 every square the map has counts as seen by the player: the seen memory of the vision plugin is not shared with the Lua host, so a menu is made for squares the stock would call unseen
	.method("isSeen", &[INT], "boolean", |c| Ok(Return::Bool(body_of_this(c)?.is_some())))
	.method("HasStairs", &[], "boolean", |_| Ok(Return::Bool(false)))
	.method("isSameStaircase", &[INT, INT, INT], "boolean", |_| Ok(Return::Bool(false)))
	.method("getApparentZ", &[FLOAT, FLOAT], "float", |c| {
		Ok(Return::Float(this_square(c)?.z as f32))
	})
}

/// What the map says of this square's floor and furniture; none with no map given, and for a square the map does not have, which is open ground too.
fn body_of_this(c: &Ctx<'_, '_>) -> Result<Option<SquareBody>, Exception> {
	let square = this_square(c)?;
	Ok(c.host.terrain().and_then(|terrain| body_of(&terrain, square)))
}

/// Whether one square can be reached from another: by the map's edges (a wall, a window or a closed door between them blocks), and with no map given by
/// the open ground of the stand-in cell.
fn reach_questions(b: ClassBuilder) -> ClassBuilder {
	b.method("isBlockedTo", &[class("IsoGridSquare")], "boolean", |c| {
		Ok(Return::Bool(edge_answer(c, is_blocked_to)?.unwrap_or(false)))
	})
	.method("isWindowTo", &[class("IsoGridSquare")], "boolean", |c| {
		Ok(Return::Bool(edge_answer(c, is_window_to)?.unwrap_or(false)))
	})
	.method("canReachTo", &[class("IsoGridSquare")], "boolean", |c| {
		Ok(Return::Bool(!edge_answer(c, is_blocked_to)?.unwrap_or(false)))
	})
	.method("isAdjacentTo", &[class("IsoGridSquare")], "boolean", |c| {
		let (here, there) = (this_square(c)?, square_arg(c, 0)?);
		let near = (here.x - there.x).abs() <= 1 && (here.y - there.y).abs() <= 1;
		Ok(Return::Bool(near && here.z == there.z))
	})
}

/// The map's answer to a question about this square and the square given as argument; none when the host has no map.
fn edge_answer(
	c: &Ctx<'_, '_>,
	question: fn(&dyn WorldView, SquarePos, SquarePos) -> bool,
) -> Result<Option<bool>, Exception> {
	let (here, there) = (this_square(c)?, square_arg(c, 0)?);
	Ok(c.host
		.terrain()
		.map(|terrain| question(&*terrain.read(), position_of(here), position_of(there))))
}

/// The container number no sprite has: its properties are empty.
const NO_SPRITE: u64 = u64::MAX;
