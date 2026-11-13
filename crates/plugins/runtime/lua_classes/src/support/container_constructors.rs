//! The constructors of `ItemContainer` (spec: sim/inventory-engine.md CO11): a free container, and one with a name, a square and a parent.

use pz_lua::{Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::host::fail;
use crate::support::params::{TEXT, class};
use crate::support::target::{Square, Target};

/// CO11: `ItemContainer.new()` and `ItemContainer.new(name, square, parent)`.
pub fn constructors(b: ClassBuilder) -> ClassBuilder {
	b.constructor(&[], |c| {
		let mut world = c.host.world_mut()?;
		let container = world.items_mut().add_free_container();
		Ok(c.host.object(&world, Target::Container(container)))
	})
	// pzr:dev D266 the parent argument takes a character or nil; the original takes any world object, which do not exist here yet
	.constructor(&[TEXT, class("IsoGridSquare"), class("IsoGameCharacter")], |c| {
		let square = match c.target_arg(1)? {
			Some(Target::Square(square)) => Some(square),
			Some(_) => return Err(fail("argument 2 is not a square")),
			None => None,
		};
		let parent = c.target_arg(2)?;
		made_container(c, c.text(0)?, parent, square)
	})
}

fn made_container(
	c: &Ctx<'_, '_>,
	name: &str,
	parent: Option<Target>,
	square: Option<Square>,
) -> Result<Return, Exception> {
	let mut world = c.host.world_mut()?;
	let container = world.items_mut().add_named_container(name);
	c.host.container_places().record(container, parent, square);
	Ok(c.host.object(&world, Target::Container(container)))
}
