//! The Lua class `zombie.iso.weather.ClimateManager$ClimateBool`: the boolean channel of the climate (whether it snows), with the same
//! controls as a float channel.

use std::rc::Rc;

use pz_climate::types::bool_channel::BoolChannel;
use pz_lua::{ClassDef, Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::climate_objects::{change_climate, with_climate};
use crate::support::host::Host;
use crate::support::params::{BOOLEAN, nothing};

pub const LONG_NAME: &str = "zombie.iso.weather.ClimateManager$ClimateBool";
/// The name and number of the one boolean channel.
const SNOW_NAME: &str = "IsSnow";
const SNOW_ID: i64 = 0;

pub fn build(host: &Rc<Host>) -> ClassDef {
	let b = ClassBuilder::new(host, "ClimateBool", LONG_NAME);
	let b = readers(b);
	controls(b).build()
}

fn read<R>(
	c: &Ctx<'_, '_>,
	read: impl FnOnce(&BoolChannel) -> R,
) -> Result<R, Exception> {
	with_climate(c.host, |manager| read(manager.snow()))
}

fn change<R>(
	c: &Ctx<'_, '_>,
	change: impl FnOnce(&mut BoolChannel) -> R,
) -> Result<R, Exception> {
	change_climate(c.host, |manager| change(manager.snow_mut()))
}

fn readers(b: ClassBuilder) -> ClassBuilder {
	b.method("getName", &[], "String", |_| Ok(Return::Text(SNOW_NAME.to_owned())))
		.method("getID", &[], "int", |_| Ok(Return::Int(SNOW_ID)))
		.method("getInternalValue", &[], "boolean", |c| {
			Ok(Return::Bool(read(c, |ch| ch.internal())?))
		})
		.method("getAdminValue", &[], "boolean", |c| {
			Ok(Return::Bool(read(c, |ch| ch.admin_value())?))
		})
		.method("getOverride", &[], "boolean", |c| {
			Ok(Return::Bool(read(c, |ch| ch.override_value())?))
		})
		.method("isEnableAdmin", &[], "boolean", |c| {
			Ok(Return::Bool(read(c, |ch| ch.is_admin_enabled())?))
		})
		.method("isEnableOverride", &[], "boolean", |c| {
			Ok(Return::Bool(read(c, |ch| ch.is_override_enabled())?))
		})
}

fn controls(b: ClassBuilder) -> ClassBuilder {
	b.method("setEnableAdmin", &[BOOLEAN], "void", |c| {
		change(c, |ch| ch.set_admin_enabled(c.bool(0)))?;
		nothing()
	})
	.method("setAdminValue", &[BOOLEAN], "void", |c| {
		change(c, |ch| ch.set_admin_value(c.bool(0)))?;
		nothing()
	})
	.method("setEnableOverride", &[BOOLEAN], "void", |c| {
		change(c, |ch| ch.set_override_enabled(c.bool(0)))?;
		nothing()
	})
	.method("setOverride", &[BOOLEAN], "void", |c| {
		change(c, |ch| ch.set_override(c.bool(0)))?;
		nothing()
	})
}
