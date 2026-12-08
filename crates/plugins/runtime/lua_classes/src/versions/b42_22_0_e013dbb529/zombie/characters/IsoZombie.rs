//! The Lua class `zombie.characters.IsoZombie`.
//!
//! Characters and the objects they hand out: `IsoPlayer`, `IsoZombie` (a stand-in that only has a position), the
//! statistics, moodles, experience, trait list, descriptor and body damage of a character.
//!
//! The behaviour is the world's (`pz-sim`): these methods turn Lua arguments into world calls and back. The names are
//! the Lua API's; what each rule does is in the sim specs (`spec/sim/body-skills.md`, `spec/sim/movement-combat.md`).

use std::rc::Rc;

use pz_actors::StateName;
use pz_lua::{ClassDef, Return};

use crate::support::builder::ClassBuilder;
use crate::support::host::Host;
use crate::support::params::class;
use crate::support::target::Target;

pub const LONG_NAME: &str = "zombie.characters.IsoZombie";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "IsoZombie", LONG_NAME)
		.parent("IsoGameCharacter")
		.constructor(&[class("IsoCell")], |c| {
			let target = Target::Zombie(c.host.next_zombie());
			let world = c.host.world()?;
			Ok(c.host.object(&world, target))
		})
		// the name of the state class the game reports; nil for a state the specs give no name for (zombie-crowd "Lua-visible API")
		.method("getCurrentStateName", &[], "String", |c| {
			let character = c.this_character()?;
			let name = c.host.world()?.part::<StateName>(character).map(|name| name.0).unwrap_or("");
			Ok(if name.is_empty() {
				Return::Null
			} else {
				Return::Text(name.to_owned())
			})
		})
		.build()
}
