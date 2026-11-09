//! The Lua class `fmod.fmod.FMODSoundBank`.
//!
//! `FMODSoundBank` and `DummySoundBank`: the tables of voices and footstep sets by alias, and the loader that fills them.
//!
//! The shipped Lua fills the bank when the sound banks load: it calls `addVoice` and `addFootstep` (14 voices and 2 footstep
//! sets in the pinned build, spec/audio/lua-audio-api.md S4). The engine side later picks a voice or a footstep sound
//! through [`SoundHost::voice`] and [`SoundHost::footstep`]. The objects `getVoice` and `getFootstep` return are plain
//! Lua tables of the entry's fields: the shapes of the original's voice and footstep objects are unmeasured.

use std::rc::Rc;

use pz_lua::{ClassDef, Return, Value};

use crate::support::builder::ClassBuilder;
use crate::support::host::Host;
use crate::support::params::{FLOAT, TEXT, nothing};
use crate::support::sound::state::{FootstepSet, Voice};

pub const LONG_NAME: &str = "fmod.fmod.FMODSoundBank";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "FMODSoundBank", LONG_NAME)
		.method("addVoice", &[TEXT, TEXT, FLOAT], "void", |c| {
			c.host.sound().add_voice(Voice {
				alias: c.text(0)?.to_owned(),
				sound: c.text(1)?.to_owned(),
				priority: c.float32(2),
			});
			nothing()
		})
		.method("addFootstep", &[TEXT, TEXT, TEXT, TEXT, TEXT], "void", |c| {
			c.host.sound().add_footstep(FootstepSet {
				alias: c.text(0)?.to_owned(),
				grass: c.text(1)?.to_owned(),
				wood: c.text(2)?.to_owned(),
				concrete: c.text(3)?.to_owned(),
				upstairs: c.text(4)?.to_owned(),
			});
			nothing()
		})
		.method("getVoice", &[TEXT], "FMODVoice", |c| {
			let Some(voice) = c.host.sound().voice(c.text(0)?) else {
				return Ok(Return::Null);
			};
			let table = c.lua().create_table();
			set_fields(
				&table,
				&[
					("alias", Value::text(&voice.alias)),
					("sound", Value::text(&voice.sound)),
					("priority", Value::Number(f64::from(voice.priority))),
				],
			)?;
			Ok(Return::Value(Value::Table(table)))
		})
		.method("getFootstep", &[TEXT], "FMODFootstep", |c| {
			let Some(set) = c.host.sound().footstep(c.text(0)?) else {
				return Ok(Return::Null);
			};
			let table = c.lua().create_table();
			set_fields(
				&table,
				&[
					("alias", Value::text(&set.alias)),
					("grass", Value::text(&set.grass)),
					("wood", Value::text(&set.wood)),
					("concrete", Value::text(&set.concrete)),
					("upstairs", Value::text(&set.upstairs)),
				],
			)?;
			Ok(Return::Value(Value::Table(table)))
		})
		.build()
}

fn set_fields(
	table: &pz_lua::Table,
	fields: &[(&str, Value)],
) -> Result<(), pz_lua::Exception> {
	for (name, value) in fields {
		table.set_str(name, value).map_err(|e| pz_lua::Exception(e.to_string()))?;
	}
	Ok(())
}
