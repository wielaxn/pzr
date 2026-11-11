//! The Lua class `java.util.ArrayList`.
//!
//! `ItemContainer` (a character's inventory, a bag's contents, a free container) and the `ArrayList` its `getItems`
//! returns (spec items-containers: capacity C, room R, transfer W). The lists the host makes of Lua values (the lists of definitions and of
//! elements) are read here too.

use std::rc::Rc;

use pz_lua::{ClassDef, Exception, HOST_OBJECT_KIND, Return, Value};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::host::{Host, fail};
use crate::support::params::INT;
use crate::support::target::Target;

pub const LONG_NAME: &str = "java.util.ArrayList";

/// The list objects: the items of a container, and the host's lists of values.
pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "ArrayList", LONG_NAME)
		.method("size", &[], "int", |c| Ok(Return::Int(list_length(c)? as i64)))
		.method("isEmpty", &[], "boolean", |c| Ok(Return::Bool(list_length(c)? == 0)))
		.method("get", &[INT], "Object", |c| {
			let at = usize::try_from(c.int(0)).map_err(|_| fail("index out of range"))?;
			if is_value_list(c) {
				return value_list(c, |list| list.get(at).cloned())?
					.map(Return::Value)
					.ok_or_else(|| fail(format!("index {at} out of range")));
			}
			let target = list_element(c, at)?;
			let world = c.host.world()?;
			Ok(c.host.object(&world, target))
		})
		.build()
}

/// Whether the list the call was made on is one of the host's lists of values.
fn is_value_list(c: &Ctx<'_, '_>) -> bool {
	c.this_bits().is_some_and(|bits| bits.kind == HOST_OBJECT_KIND)
}

/// Runs `read` on the values of the host's list the call was made on.
fn value_list<R>(
	c: &Ctx<'_, '_>,
	read: impl FnOnce(&Vec<Value>) -> R,
) -> Result<R, Exception> {
	c.host.client().lists.with(c.call(), |list| read(list))
}

fn list_length(c: &Ctx<'_, '_>) -> Result<usize, Exception> {
	if is_value_list(c) {
		return value_list(c, Vec::len);
	}
	match c.this()? {
		Target::ItemList(container) => {
			Ok(c.host.world()?.items().container(container).items().len())
		}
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
		_ => Err(out_of_range()),
	}
}
