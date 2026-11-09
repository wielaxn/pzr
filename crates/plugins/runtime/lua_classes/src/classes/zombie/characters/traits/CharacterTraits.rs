//! The Lua class `zombie.characters.traits.CharacterTraits`.
//!
//! Characters and the objects they hand out: `IsoPlayer`, `IsoZombie` (a stand-in that only has a position), the
//! statistics, moodles, experience, trait list, descriptor and body damage of a character.
//!
//! The behaviour is the world's (`pz-sim`): these methods turn Lua arguments into world calls and back. The names are
//! the Lua API's; what each rule does is in the sim specs (`spec/sim/body-skills.md`, `spec/sim/movement-combat.md`).

use std::rc::Rc;

use pz_actors::traits::TraitSet;
use pz_lua::{ClassDef, Return};

use crate::support::builder::ClassBuilder;
use crate::support::host::{Host, fail};
use crate::support::params::{class, nothing};

pub const LONG_NAME: &str = "zombie.characters.traits.CharacterTraits";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "CharacterTraits", LONG_NAME)
		.method("add", &[class("CharacterTrait")], "void", |c| {
			let handle = c.this_character()?;
			let which = c
				.enum_value_arg(0)?
				.character_trait()
				.ok_or_else(|| fail("not a CharacterTrait"))?;
			c.host.world_mut()?.add_trait(handle, which).map_err(fail)?;
			nothing()
		})
		.method("get", &[class("CharacterTrait")], "boolean", |c| {
			let which = c
				.enum_value_arg(0)?
				.character_trait()
				.ok_or_else(|| fail("not a CharacterTrait"))?;
			let world = c.host.world()?;
			let traits = world.part::<TraitSet>(c.this_character()?).map_err(fail)?;
			Ok(Return::Bool(traits.has(which)))
		})
		.build()
}
