//! The Lua class `java.util.ArrayList`.
//!
//! `ItemContainer` (a character's inventory, a bag's contents, a free container) and the `ArrayList` its `getItems`
//! returns (spec items-containers: capacity C, room R, transfer W).

use std::rc::Rc;

use pz_lua::{ClassDef, Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::host::{Host, fail};
use crate::support::params::INT;
use crate::support::target::Target;

pub const LONG_NAME: &str = "java.util.ArrayList";

/// The list objects: the items of a container and the list of professions.
pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "ArrayList", LONG_NAME)
		.method("size", &[], "int", |c| Ok(Return::Int(list_length(c)? as i64)))
		.method("isEmpty", &[], "boolean", |c| Ok(Return::Bool(list_length(c)? == 0)))
		.method("get", &[INT], "Object", |c| {
			let at = usize::try_from(c.int(0)).map_err(|_| fail("index out of range"))?;
			let target = list_element(c, at)?;
			let world = c.host.world()?;
			Ok(c.host.object(&world, target))
		})
		.build()
}

fn list_length(c: &Ctx<'_, '_>) -> Result<usize, Exception> {
	match c.this()? {
		Target::ItemList(container) => {
			Ok(c.host.world()?.items().container(container).items().len())
		}
		Target::ProfessionList => Ok(c.host.professions().len()),
		_ => Err(fail("not a list")),
	}
}

fn list_element(
	c: &Ctx<'_, '_>,
	at: usize,
) -> Result<Target, Exception> {
	let out_of_range = || fail(format!("index {at} out of range"));
	match c.this()? {
		Target::ItemList(container) => {
			let world = c.host.world()?;
			let item = world
				.items()
				.container(container)
				.items()
				.get(at)
				.copied()
				.ok_or_else(out_of_range)?;
			Ok(Target::Item(item))
		}
		Target::ProfessionList if at < c.host.professions().len() => {
			Ok(Target::Profession(at as u32))
		}
		_ => Err(out_of_range()),
	}
}
