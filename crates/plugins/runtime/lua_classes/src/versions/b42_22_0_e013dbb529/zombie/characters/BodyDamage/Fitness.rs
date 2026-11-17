//! The Lua class `zombie.characters.BodyDamage.Fitness`: the exercise tracking of a character.
//!
//! A character who has never exercised: no regularity is kept for any exercise (the map is empty, a regularity reads 0) and no exercise leaves a stiffness
//! (the time and the increase of every muscle group read 0). Measured on the stock with a new character (window sweep, `fitness_values`).

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::builder::ClassBuilder;
use crate::support::host::Host;
use crate::support::params::{TEXT, nothing};

pub const LONG_NAME: &str = "zombie.characters.BodyDamage.Fitness";

/// What every regularity and every stiffness reads for a character who has not exercised.
const NOT_EXERCISED: f64 = 0.0;

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "Fitness", LONG_NAME)
		// pzr:dev D294 the exercise tracking is not modelled: starting it changes nothing a rule reads, and no exercise is remembered
		.method("init", &[], "void", |_| nothing())
		.method("getRegularity", &[TEXT], "double", |_| Ok(Return::Double(NOT_EXERCISED)))
		.method("getCurrentExeStiffnessTimer", &[TEXT], "double", |_| Ok(Return::Double(NOT_EXERCISED)))
		.method("getCurrentExeStiffnessInc", &[TEXT], "double", |_| Ok(Return::Double(NOT_EXERCISED)))
		.method("getRegularityMap", &[], "HashMap", |c| Ok(c.host.client().maps.make("HashMap", Vec::new())))
		.build()
}
