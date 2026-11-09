//! The Lua class `fmod.fmod.FMODAudio`.
//!
//! `AmbientStreamManager` and `FMODAudio`.
//!
//! The ambience manager's calls are the engine's own per-frame work and a few that scripts and the map call: they are
//! accepted and make no sound here, because what the ambience driver starts, and when, is unmeasured
//! (spec/audio/categories.md, row 5; task A5). `FMODAudio` is the handle a play call returns: it stops, asks and sets
//! the volume of the one sound it stands for.

use std::rc::Rc;

use pz_audio::{SoundId, StopMode};
use pz_lua::{ClassDef, Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::host::Host;
use crate::support::params::{FLOAT, nothing};
use crate::support::target::Target;

pub const LONG_NAME: &str = "fmod.fmod.FMODAudio";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "FMODAudio", LONG_NAME)
		.method("isPlaying", &[], "boolean", |c| {
			let id = this_sound(c)?;
			Ok(Return::Bool(c.host.sound().with_backend(|b| b.is_playing(id))))
		})
		.method("stop", &[], "void", |c| {
			let id = this_sound(c)?;
			c.host.sound().with_backend(|b| b.stop(id, StopMode::Immediate));
			nothing()
		})
		.method("setVolume", &[FLOAT], "void", |c| {
			let (id, volume) = (this_sound(c)?, c.float32(0));
			c.host.sound().with_backend(|b| b.set_volume(id, volume));
			nothing()
		})
		.build()
}

/// The sound id the handle the method was called on stands for.
fn this_sound(c: &Ctx<'_, '_>) -> Result<SoundId, Exception> {
	match c.this()? {
		Target::Audio(raw) => Ok(SoundId::from_raw(raw)),
		_ => Err(Exception("not a sound handle".to_owned())),
	}
}
