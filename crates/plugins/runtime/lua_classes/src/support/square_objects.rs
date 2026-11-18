//! The objects a square lists to the Lua: the map's furniture, walls and floor, each turned into an object whose sprite makes its containers, and the
//! objects of the items lying on the floor after them (spec: world-containers.md WC1, WC5, WC16).

use pz_lua::{Exception, Return, Value};

use crate::support::builder::Ctx;
use crate::support::character_events::object_value;
use crate::support::floor_members::world_object_targets;
use crate::support::loot::fill::fill_at_first_sight;
use crate::support::map_squares::{MapObjectFacts, objects_of};
use crate::support::object_members::make_containers_of_sprite;
use crate::support::target::{Square, Target};

/// The class name of the lists the host makes.
const LIST_CLASS: &str = "ArrayList";

/// `getObjects`: the map's objects of the square in the map's order, then the world objects of the items on its floor in the order they were put down.
pub fn objects_list(
	c: &Ctx<'_, '_>,
	square: Square,
) -> Result<Return, Exception> {
	let mut targets = map_object_targets(c, square)?;
	targets.extend(world_object_targets(c, square)?);
	let values = targets
		.into_iter()
		.map(|target| object_value(c, target))
		.collect::<Result<Vec<Value>, Exception>>()?;
	Ok(c.host.client().lists.make(LIST_CLASS, values))
}

/// The Lua objects of the map's objects on the square. An object seen for the first time gets the containers its sprite makes (C1 to C4). A host with no map
/// has none.
fn map_object_targets(
	c: &Ctx<'_, '_>,
	square: Square,
) -> Result<Vec<Target>, Exception> {
	let Some(terrain) = c.host.terrain() else {
		return Ok(Vec::new());
	};
	objects_of(&terrain, square)
		.iter()
		.map(|facts| map_object(c, square, facts).map(Target::Object))
		.collect()
}

/// The Lua object of the map's object the facts describe, made now when it is seen for the first time.
pub fn map_object_target(
	c: &Ctx<'_, '_>,
	square: Square,
	facts: &MapObjectFacts,
) -> Result<Target, Exception> {
	map_object(c, square, facts).map(Target::Object)
}

fn map_object(
	c: &Ctx<'_, '_>,
	square: Square,
	facts: &MapObjectFacts,
) -> Result<u32, Exception> {
	let sprite = c.host.client().sprites.borrow_mut().number_of(&facts.sprite);
	let (object, made_now) = c.host.object_book().map_object(square, facts.index, sprite, facts.kind);
	if made_now {
		make_containers_of_sprite(c, object)?;
		fill_at_first_sight(c, object)?;
	}
	Ok(object)
}
