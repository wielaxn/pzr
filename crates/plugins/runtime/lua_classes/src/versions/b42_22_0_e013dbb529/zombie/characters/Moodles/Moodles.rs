//! The Lua class `zombie.characters.Moodles.Moodles`.
//!
//! Characters and the objects they hand out: `IsoPlayer`, `IsoZombie` (a stand-in that only has a position), the
//! statistics, moodles, experience, trait list, descriptor and body damage of a character.
//!
//! The behaviour is the world's (`pz-sim`): these methods turn Lua arguments into world calls and back. The names are
//! the Lua API's; what each rule does is in the sim specs (`spec/sim/body-skills.md`, `spec/sim/movement-combat.md`) and in
//! `spec/ui/body-and-moodles.md` for the texts the panel shows.

use std::rc::Rc;

use pz_lua::{ClassDef, Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::client::moodle_kind::MoodleKind;
use crate::support::client::moodle_text::{TOP_LEVEL, description, display_name};
use crate::support::host::{Host, fail};
use crate::support::params::class;

pub const LONG_NAME: &str = "zombie.characters.Moodles.Moodles";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "Moodles", LONG_NAME)
		.method("getMoodleLevel", &[class("MoodleType")], "int", |c| {
			// pzr:dev D621 a moodle with no model here (windchill, the cold and the heat, the smell among them) is at level 0
			let Ok(moodle) = c.moodle_arg(0) else {
				return Ok(Return::Int(0));
			};
			let world = c.host.world()?;
			let level = world.moodle_level(c.this_character()?, moodle).map_err(fail)?;
			Ok(Return::Int(i64::from(level)))
		})
		.method("isMaxMoodleLevel", &[class("MoodleType")], "boolean", |c| {
			let Ok(moodle) = c.moodle_arg(0) else {
				return Ok(Return::Bool(false));
			};
			let world = c.host.world()?;
			let level = world.moodle_level(c.this_character()?, moodle).map_err(fail)?;
			Ok(Return::Bool(level >= TOP_LEVEL))
		})
		.method("getMoodleDisplayString", &[class("MoodleType")], "String", |c| {
			let (kind, level) = kind_and_level(c)?;
			Ok(Return::Text(display_name(c.host.client(), kind, level)))
		})
		.method("getMoodleDescriptionString", &[class("MoodleType")], "String", |c| {
			let (kind, level) = kind_and_level(c)?;
			Ok(Return::Text(description(c.host.client(), kind, level)))
		})
		.method("Update", &[], "void", |c| {
			let character = c.this_character()?;
			c.host.world_mut()?.update_moodles(character).map_err(fail)?;
			Ok(Return::Null)
		})
		.build()
}

/// The kind of moodle named by the first argument and the level the character has of it.
fn kind_and_level(c: &Ctx<'_, '_>) -> Result<(MoodleKind, u8), Exception> {
	let moodle = c.moodle_arg(0)?;
	let world = c.host.world()?;
	let level = world.moodle_level(c.this_character()?, moodle).map_err(fail)?;
	Ok((MoodleKind::of_actor(moodle), level))
}
