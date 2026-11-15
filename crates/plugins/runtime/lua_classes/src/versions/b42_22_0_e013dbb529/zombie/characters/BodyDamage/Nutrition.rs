//! The Lua class `zombie.characters.BodyDamage.Nutrition`: the body weight and the calories of a character (spec/sim/player-creation.md PS6, PX2).

use std::rc::Rc;

use pz_actors::creation::start_weight::start_weight;
use pz_actors::ecs::components::nutrition::Nutrition;
use pz_lua::{ClassDef, Return};

use crate::support::builder::ClassBuilder;
use crate::support::host::{Host, fail};
use crate::support::params::{DOUBLE, nothing};

pub const LONG_NAME: &str = "zombie.characters.BodyDamage.Nutrition";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "Nutrition", LONG_NAME)
		.method("getWeight", &[], "double", |c| {
			let held: Nutrition = c.host.world()?.part(c.this_character()?).map_err(fail)?;
			Ok(Return::Double(f64::from(held.weight_kg)))
		})
		.method("setWeight", &[DOUBLE], "void", |c| {
			let (handle, weight) = (c.this_character()?, c.float32(0));
			let mut world = c.host.world_mut()?;
			world
				.change_part(handle, |held: &mut Nutrition| held.weight_kg = weight)
				.map_err(fail)?;
			nothing()
		})
		.method("getCalories", &[], "float", |c| {
			let held: Nutrition = c.host.world()?.part(c.this_character()?).map_err(fail)?;
			Ok(Return::Float(held.calories))
		})
		.method("setCalories", &[DOUBLE], "void", |c| {
			let (handle, calories) = (c.this_character()?, c.float32(0));
			let mut world = c.host.world_mut()?;
			world
				.change_part(handle, |held: &mut Nutrition| held.calories = calories)
				.map_err(fail)?;
			nothing()
		})
		.method("getLipids", &[], "float", |c| {
			let held: Nutrition = c.host.world()?.part(c.this_character()?).map_err(fail)?;
			Ok(Return::Float(held.lipids))
		})
		.method("getCarbohydrates", &[], "float", |c| {
			let held: Nutrition = c.host.world()?.part(c.this_character()?).map_err(fail)?;
			Ok(Return::Float(held.carbohydrates))
		})
		.method("getProteins", &[], "float", |c| {
			let held: Nutrition = c.host.world()?.part(c.this_character()?).map_err(fail)?;
			Ok(Return::Float(held.proteins))
		})
		// pzr:dev D546 the weight is never gaining or losing: no rule moves the body weight with the calories yet, so the three indicators answer no
		.method("isIncWeight", &[], "boolean", |_| Ok(Return::Bool(false)))
		.method("isIncWeightLot", &[], "boolean", |_| Ok(Return::Bool(false)))
		.method("isDecWeight", &[], "boolean", |_| Ok(Return::Bool(false)))
		.method("applyWeightFromTraits", &[], "void", |c| {
			let handle = c.this_character()?;
			let traits = c.host.known_traits(handle)?;
			let weight = start_weight(&traits);
			let mut world = c.host.world_mut()?;
			world
				.change_part(handle, |held: &mut Nutrition| held.weight_kg = weight)
				.map_err(fail)?;
			nothing()
		})
		.build()
}
