//! The Lua class `zombie.characters.BodyDamage.Fitness`: the exercise tracking of a character.

use std::rc::Rc;

use pz_lua::ClassDef;

use crate::support::builder::ClassBuilder;
use crate::support::host::Host;
use crate::support::params::nothing;

pub const LONG_NAME: &str = "zombie.characters.BodyDamage.Fitness";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "Fitness", LONG_NAME)
		// pzr:dev D294 the exercise tracking is not modelled: starting it changes nothing a rule reads, and no exercise is remembered
		.method("init", &[], "void", |_| nothing())
		.build()
}
