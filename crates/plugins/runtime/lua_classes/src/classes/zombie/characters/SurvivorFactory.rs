//! The Lua class `zombie.characters.SurvivorFactory`.
//!
//! The survivor factory: a survivor description for the scenarios, and the lists of forenames and surnames the shipped Lua registers.
//!
//! The cell is a stub: every square is loaded, free ground, and a rectangle of them (the host's [`CellLayout`]) is
//! a room. That is all the scenario runner asks of a square (where to put the scenario player).

use std::rc::Rc;

use pz_lua::ClassDef;

use crate::support::builder::ClassBuilder;
use crate::support::host::Host;
use crate::support::params::{TEXT, nothing};
use crate::support::target::Target;

pub const LONG_NAME: &str = "zombie.characters.SurvivorFactory";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "SurvivorFactory", LONG_NAME)
		.static_fn("CreateSurvivor", &[], "SurvivorDesc", |c| {
			let world = c.host.world()?;
			Ok(c.host.object(&world, Target::SurvivorDescription))
		})
		.static_fn("addMaleForename", &[TEXT], "void", |c| {
			c.host.survivor_names().add_male_forename(c.text(0)?);
			nothing()
		})
		.static_fn("addFemaleForename", &[TEXT], "void", |c| {
			c.host.survivor_names().add_female_forename(c.text(0)?);
			nothing()
		})
		.static_fn("addSurname", &[TEXT], "void", |c| {
			c.host.survivor_names().add_surname(c.text(0)?);
			nothing()
		})
		.build()
}
