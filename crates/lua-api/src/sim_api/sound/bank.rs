//! `FMODSoundBank` and `DummySoundBank`: the tables of voices and footstep sets by alias, and the loader that fills them.
//!
//! The shipped Lua fills the bank when the sound banks load: it calls `addVoice` and `addFootstep` (14 voices and 2 footstep
//! sets in the pinned build, spec/audio/lua-audio-api.md S4). The engine side later picks a voice or a footstep sound
//! through [`SoundHost::voice`] and [`SoundHost::footstep`]. The objects `getVoice` and `getFootstep` return are plain
//! Lua tables of the entry's fields: the shapes of the original's voice and footstep objects are unmeasured.

use std::rc::Rc;

use pz_lua::{ClassDef, Lua, LuaError, Return, Value};

use super::super::builder::ClassBuilder;
use super::super::host::Host;
use super::super::target::Target;
use super::state::{FootstepSet, Voice};
use super::{FLOAT, TEXT, nothing};

/// The global Lua function that fills the banks (defined by the shipped Lua, run for the event `OnLoadSoundBanks`).
pub const BANK_LOADER_FUNCTION: &str = "doLoadSoundbanks";

/// What running the loader did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoaderRun {
	/// Whether the loader function existed and was called.
	pub ran: bool,
	/// Voices in the bank afterwards.
	pub voices: usize,
	/// Footstep sets in the bank afterwards.
	pub footsteps: usize,
}

pub fn classes(host: &Rc<Host>) -> Vec<ClassDef> {
	vec![sound_bank(host), dummy_sound_bank(host)]
}

fn sound_bank(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "FMODSoundBank", "fmod.fmod.FMODSoundBank")
		.method("addVoice", &[TEXT, TEXT, FLOAT], "void", |c| {
			c.host.sound().add_voice(Voice {
				alias: c.text(0)?.to_owned(),
				sound: c.text(1)?.to_owned(),
				priority: c.float32(2),
			});
			nothing()
		})
		.method(
			"addFootstep",
			&[TEXT, TEXT, TEXT, TEXT, TEXT],
			"void",
			|c| {
				c.host.sound().add_footstep(FootstepSet {
					alias: c.text(0)?.to_owned(),
					grass: c.text(1)?.to_owned(),
					wood: c.text(2)?.to_owned(),
					concrete: c.text(3)?.to_owned(),
					upstairs: c.text(4)?.to_owned(),
				});
				nothing()
			},
		)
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

fn set_fields(table: &pz_lua::Table, fields: &[(&str, Value)]) -> Result<(), pz_lua::Exception> {
	for (name, value) in fields {
		table
			.set_str(name, value)
			.map_err(|e| pz_lua::Exception(e.to_string()))?;
	}
	Ok(())
}

/// The bank that takes everything and keeps nothing (what a host with no sound hands out).
fn dummy_sound_bank(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "DummySoundBank", "zombie.audio.DummySoundBank")
		.method("addVoice", &[TEXT, TEXT, FLOAT], "void", |_| nothing())
		.method(
			"addFootstep",
			&[TEXT, TEXT, TEXT, TEXT, TEXT],
			"void",
			|_| nothing(),
		)
		.method("getVoice", &[TEXT], "FMODVoice", |_| Ok(Return::Null))
		.method("getFootstep", &[TEXT], "FMODFootstep", |_| Ok(Return::Null))
		.build()
}

/// Runs the shipped Lua's bank loader with the bank object. Does nothing when the Lua has not defined it (the shipped
/// Lua has not been booted). A Lua error inside the loader is returned; the entries added before it stay.
pub fn run_sound_bank_loader(host: &Host, lua: &Lua) -> Result<LoaderRun, LuaError> {
	let sound = host.sound();
	let loader = lua.globals().get_str(BANK_LOADER_FUNCTION)?;
	let Value::Function(loader) = loader else {
		return Ok(LoaderRun {
			ran: false,
			voices: sound.voice_count(),
			footsteps: sound.footstep_count(),
		});
	};
	let bank = lua.make_object(host.bits_of(Target::SoundBank), "FMODSoundBank")?;
	loader.call(&[bank])?;
	sound.note_bank_load();
	Ok(LoaderRun {
		ran: true,
		voices: sound.voice_count(),
		footsteps: sound.footstep_count(),
	})
}
