//! The Lua class `zombie.iso.weather.ClimateManager$ClimateFloat`: one float channel of the climate (spec/sim/calendar-climate.md "Control and
//! reading": the natural value, an admin value that replaces it at once, an override with an interpolation, the final value the getters answer).

use std::rc::Rc;

use pz_climate::types::float_channel::FloatChannel;
use pz_lua::{ClassDef, Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::climate_objects::{ClimateObject, change_climate, this_object, with_climate};
use crate::support::host::{Host, fail};
use crate::support::params::{BOOLEAN, FLOAT, nothing};

pub const LONG_NAME: &str = "zombie.iso.weather.ClimateManager$ClimateFloat";

pub fn build(host: &Rc<Host>) -> ClassDef {
	let b = ClassBuilder::new(host, "ClimateFloat", LONG_NAME);
	let b = readers(b);
	let b = admin_controls(b);
	override_controls(b).build()
}

/// The channel the method was called on, read through `read`.
fn read<R>(
	c: &Ctx<'_, '_>,
	read: impl FnOnce(&FloatChannel) -> R,
) -> Result<R, Exception> {
	let ClimateObject::Float(id) = this_object(c)? else {
		return Err(fail("the object is not a float channel"));
	};
	with_climate(c.host, |manager| read(manager.float(id)))
}

/// The channel the method was called on, changed through `change`.
fn change<R>(
	c: &Ctx<'_, '_>,
	change: impl FnOnce(&mut FloatChannel) -> R,
) -> Result<R, Exception> {
	let ClimateObject::Float(id) = this_object(c)? else {
		return Err(fail("the object is not a float channel"));
	};
	change_climate(c.host, |manager| change(manager.float_mut(id)))
}

fn readers(b: ClassBuilder) -> ClassBuilder {
	b.method("getName", &[], "String", |c| Ok(Return::Text(read(c, |ch| ch.id.name().to_owned())?)))
		.method("getID", &[], "int", |c| Ok(Return::Int(read(c, |ch| ch.id.index() as i64)?)))
		.method("getMin", &[], "float", |c| Ok(Return::Float(read(c, |ch| ch.id.range().0)?)))
		.method("getMax", &[], "float", |c| Ok(Return::Float(read(c, |ch| ch.id.range().1)?)))
		.method("getInternalValue", &[], "float", |c| {
			Ok(Return::Float(read(c, |ch| ch.internal())?))
		})
		.method("getFinalValue", &[], "float", |c| {
			Ok(Return::Float(read(c, |ch| ch.final_value())?))
		})
}

fn admin_controls(b: ClassBuilder) -> ClassBuilder {
	b.method("isEnableAdmin", &[], "boolean", |c| {
		Ok(Return::Bool(read(c, |ch| ch.is_admin_enabled())?))
	})
	.method("setEnableAdmin", &[BOOLEAN], "void", |c| {
		change(c, |ch| ch.set_admin_enabled(c.bool(0)))?;
		nothing()
	})
	.method("getAdminValue", &[], "float", |c| Ok(Return::Float(read(c, |ch| ch.admin_value())?)))
	.method("setAdminValue", &[FLOAT], "void", |c| {
		change(c, |ch| ch.set_admin_value(c.float32(0)))?;
		nothing()
	})
}

fn override_controls(b: ClassBuilder) -> ClassBuilder {
	b.method("isEnableOverride", &[], "boolean", |c| {
		Ok(Return::Bool(read(c, |ch| ch.is_override_enabled())?))
	})
	.method("setEnableOverride", &[BOOLEAN], "void", |c| {
		change(c, |ch| ch.set_override_enabled(c.bool(0)))?;
		nothing()
	})
	.method("getOverride", &[], "float", |c| Ok(Return::Float(read(c, |ch| ch.override_value())?)))
	.method("getOverrideInterpolate", &[], "float", |c| {
		Ok(Return::Float(read(c, |ch| ch.override_share())?))
	})
	.method("setOverride", &[FLOAT, FLOAT], "void", |c| {
		change(c, |ch| ch.set_override(c.float32(0), c.float32(1)))?;
		nothing()
	})
}
