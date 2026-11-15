//! The Lua class `zombie.iso.weather.ClimateManager$ClimateColor`: a colour channel of the climate (the global light colour and the new fog
//! colour). The switches of the admin and override controls work; the colours themselves are not read (the light colour of the day is not
//! modelled, deviation D284).

use std::rc::Rc;

use pz_climate::types::color_channel::ColorChannel;
use pz_lua::{ClassDef, Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::climate_objects::{ClimateObject, change_climate, this_object, with_climate};
use crate::support::host::{Host, fail};
use crate::support::params::{BOOLEAN, nothing};

pub const LONG_NAME: &str = "zombie.iso.weather.ClimateManager$ClimateColor";
const GLOBAL_LIGHT_NAME: &str = "GlobalLight";
const NEW_FOG_NAME: &str = "NewFog";
const GLOBAL_LIGHT_ID: u8 = 0;

pub fn build(host: &Rc<Host>) -> ClassDef {
	let b = ClassBuilder::new(host, "ClimateColor", LONG_NAME);
	let b = readers(b);
	controls(b).build()
}

fn kind(c: &Ctx<'_, '_>) -> Result<u8, Exception> {
	match this_object(c)? {
		ClimateObject::Color(kind) => Ok(kind),
		_ => Err(fail("the object is not a colour channel")),
	}
}

fn read<R>(
	c: &Ctx<'_, '_>,
	read: impl FnOnce(&ColorChannel) -> R,
) -> Result<R, Exception> {
	let kind = kind(c)?;
	with_climate(c.host, |manager| {
		read(if kind == GLOBAL_LIGHT_ID {
			manager.global_light()
		} else {
			manager.new_fog()
		})
	})
}

fn change<R>(
	c: &Ctx<'_, '_>,
	change: impl FnOnce(&mut ColorChannel) -> R,
) -> Result<R, Exception> {
	let kind = kind(c)?;
	change_climate(c.host, |manager| {
		change(if kind == GLOBAL_LIGHT_ID {
			manager.global_light_mut()
		} else {
			manager.new_fog_mut()
		})
	})
}

fn readers(b: ClassBuilder) -> ClassBuilder {
	b.method("getName", &[], "String", |c| {
		let name = if kind(c)? == GLOBAL_LIGHT_ID {
			GLOBAL_LIGHT_NAME
		} else {
			NEW_FOG_NAME
		};
		Ok(Return::Text(name.to_owned()))
	})
	.method("getID", &[], "int", |c| Ok(Return::Int(i64::from(kind(c)?))))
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
	.method("setEnableOverride", &[BOOLEAN], "void", |c| {
		change(c, |ch| ch.set_override_enabled(c.bool(0)))?;
		nothing()
	})
}
