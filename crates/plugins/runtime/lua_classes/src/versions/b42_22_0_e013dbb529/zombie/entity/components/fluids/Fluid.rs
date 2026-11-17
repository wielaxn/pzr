//! The Lua class `zombie.entity.components.fluids.Fluid`.
//!
//! Fluids and free-standing fluid containers (spec items-containers L): `Fluid.Get`, `FluidContainer` and the
//! `Color` its `getColor` returns.

use std::rc::Rc;

use pz_data_items::fluids::FLUID_CATEGORIES;
use pz_lua::{ClassDef, ParamType, Return};

use crate::support::builder::ClassBuilder;
use crate::support::container_finders::request::tag_text;
use crate::support::host::{Host, fail};
use crate::support::target::Target;

pub const LONG_NAME: &str = "zombie.entity.components.fluids.Fluid";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "Fluid", LONG_NAME)
		.static_fn("Get", &[ParamType::Text], "Fluid", |c| {
			let world = c.host.world()?;
			let data = world.item_data().map_err(fail)?;
			let name = c.text(0)?;
			let id = data.fluids.find(name).ok_or_else(|| fail(format!("no fluid {name}")))?;
			Ok(c.host.object(&world, Target::Fluid(id)))
		})
		.method("getFluidTypeString", &[], "String", |c| {
			let Target::Fluid(id) = c.this()? else {
				return Err(fail("not a fluid"));
			};
			let world = c.host.world()?;
			let data = world.item_data().map_err(fail)?;
			Ok(Return::Text(data.fluids.info(id).name.clone()))
		})
		.method("isCategory", &[ParamType::Object], "boolean", |c| {
			let Target::Fluid(id) = c.this()? else {
				return Err(fail("not a fluid"));
			};
			let wanted = tag_text(c, 0)?;
			let world = c.host.world()?;
			let data = world.item_data().map_err(fail)?;
			let has = data.fluids.info(id).categories.iter().any(|&at| FLUID_CATEGORIES[at].eq_ignore_ascii_case(&wanted));
			Ok(Return::Bool(has))
		})
		.describe(|host, target| match (target, host.world()) {
			(Target::Fluid(id), Ok(world)) => {
				world.item_data().map(|data| data.fluids.info(id).name.clone()).unwrap_or_default()
			}
			_ => String::new(),
		})
		.build()
}
