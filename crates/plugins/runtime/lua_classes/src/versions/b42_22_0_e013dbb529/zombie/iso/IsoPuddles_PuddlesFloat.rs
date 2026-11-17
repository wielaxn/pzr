//! The Lua class `zombie.iso.IsoPuddles$PuddlesFloat`: one puddle value and its admin override (spec weather WP20).

use std::rc::Rc;

use pz_climate::puddles::puddle_values::PuddleId;
use pz_lua::{ClassDef, Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::climate_objects::{ClimateObject, change_climate, this_object, with_climate};
use crate::support::host::{Host, fail};
use crate::support::params::{BOOLEAN, FLOAT, nothing};

pub const LONG_NAME: &str = "zombie.iso.IsoPuddles$PuddlesFloat";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "PuddlesFloat", LONG_NAME)
		.method("getFinalValue", &[], "float", |c| {
			let id = id_of(c)?;
			Ok(Return::Float(with_climate(c.host, |manager| {
				manager.puddles().float(id).final_value()
			})?))
		})
		.method("getInternalValue", &[], "float", |c| {
			let id = id_of(c)?;
			Ok(Return::Float(with_climate(c.host, |manager| {
				manager.puddles().float(id).internal()
			})?))
		})
		.method("getAdminValue", &[], "float", |c| {
			let id = id_of(c)?;
			Ok(Return::Float(with_climate(c.host, |manager| {
				manager.puddles().float(id).admin_value()
			})?))
		})
		.method("isEnableAdmin", &[], "boolean", |c| {
			let id = id_of(c)?;
			Ok(Return::Bool(with_climate(c.host, |manager| {
				manager.puddles().float(id).is_admin_enabled()
			})?))
		})
		.method("setAdminValue", &[FLOAT], "void", |c| {
			let (id, value) = (id_of(c)?, c.float32(0));
			change_climate(c.host, |manager| {
				manager.puddles_mut().float_mut(id).set_admin_value(value)
			})?;
			nothing()
		})
		.method("setEnableAdmin", &[BOOLEAN], "void", |c| {
			let (id, enabled) = (id_of(c)?, c.bool(0));
			change_climate(c.host, |manager| {
				manager.puddles_mut().float_mut(id).set_admin_enabled(enabled)
			})?;
			nothing()
		})
		.build()
}

fn id_of(c: &Ctx<'_, '_>) -> Result<PuddleId, Exception> {
	match this_object(c)? {
		ClimateObject::PuddleFloat(number) => {
			PuddleId::from_index(usize::from(number)).ok_or_else(|| fail("no such puddle value"))
		}
		_ => Err(fail("the object is not a puddle value")),
	}
}
