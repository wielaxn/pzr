//! The Lua class `zombie.AmbientStreamManager`.
//!
//! `AmbientStreamManager` and `FMODAudio`.
//!
//! The ambience manager's calls are the engine's own per-frame work and a few that scripts and the map call: they are
//! accepted and make no sound here, because what the ambience driver starts, and when, is unmeasured
//! (spec/audio/categories.md, row 5; task A5). `FMODAudio` is the handle a play call returns: it stops, asks and sets
//! the volume of the one sound it stands for.

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::builder::ClassBuilder;
use crate::support::host::Host;
use crate::support::params::{BOOLEAN, FLOAT, INT, TEXT, class, nothing};

pub const LONG_NAME: &str = "zombie.AmbientStreamManager";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "AmbientStreamManager", LONG_NAME)
		.method("isParameterInsideTrue", &[], "boolean", |_| Ok(Return::Bool(false)))
		.method("addAmbient", &[TEXT, INT, INT, INT, FLOAT], "void", |_| nothing())
		.method("addAmbientEmitter", &[FLOAT, FLOAT, INT, TEXT], "void", |_| nothing())
		.method("addDaytimeAmbientEmitter", &[FLOAT, FLOAT, INT, TEXT], "void", |_| nothing())
		.method("addBlend", &[TEXT, FLOAT, BOOLEAN, BOOLEAN, BOOLEAN, BOOLEAN], "void", |_| {
			nothing()
		})
		.method("addRandomAmbient", &[], "void", |_| nothing())
		.method("addRandomAmbient", &[BOOLEAN], "void", |_| nothing())
		.method("checkHaveElectricity", &[], "void", |_| nothing())
		.method("doAlarm", &[class("RoomDef")], "void", |_| nothing())
		.method("doGunEvent", &[], "void", |_| nothing())
		.method("doOneShotAmbients", &[], "void", |_| nothing())
		.method("handleThunderEvent", &[INT, INT], "void", |_| nothing())
		.method("init", &[], "void", |_| nothing())
		.method("stop", &[], "void", |_| nothing())
		.method("update", &[], "void", |_| nothing())
		.build()
}
