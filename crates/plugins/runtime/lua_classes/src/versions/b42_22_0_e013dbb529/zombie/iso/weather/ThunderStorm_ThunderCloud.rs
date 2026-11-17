//! The Lua class `zombie.iso.weather.ThunderStorm$ThunderCloud`: one thunder cloud (spec weather WP21).

use std::rc::Rc;

use pz_climate::thunder::thunder_cloud::ThunderCloud;
use pz_lua::{ClassDef, Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::climate_objects::{ClimateObject, this_object, with_climate};
use crate::support::host::{Host, fail};

pub const LONG_NAME: &str = "zombie.iso.weather.ThunderStorm$ThunderCloud";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "ThunderCloud", LONG_NAME)
		.method("getCurrentX", &[], "float", |c| {
			Ok(Return::Float(cloud(c, |cloud| cloud.position().x)?))
		})
		.method("getCurrentY", &[], "float", |c| {
			Ok(Return::Float(cloud(c, |cloud| cloud.position().y)?))
		})
		.method("getRadius", &[], "float", |c| Ok(Return::Float(cloud(c, ThunderCloud::radius)?)))
		.method("getStrength", &[], "float", |c| {
			Ok(Return::Float(cloud(c, ThunderCloud::strength)?))
		})
		.method("isRunning", &[], "boolean", |c| {
			Ok(Return::Bool(cloud(c, ThunderCloud::is_running)?))
		})
		.build()
}

fn cloud<R>(
	c: &Ctx<'_, '_>,
	read: impl FnOnce(&ThunderCloud) -> R,
) -> Result<R, Exception> {
	let ClimateObject::ThunderCloud(index) = this_object(c)? else {
		return Err(fail("the object is not a thunder cloud"));
	};
	with_climate(c.host, |manager| manager.thunder().clouds().get(usize::from(index)).map(read))?
		.ok_or_else(|| fail("the cloud has ended"))
}
