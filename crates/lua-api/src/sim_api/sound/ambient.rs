//! `AmbientStreamManager` and `FMODAudio`.
//!
//! The ambience manager's calls are the engine's own per-frame work and a few that scripts and the map call: they are
//! accepted and make no sound here, because what the ambience driver starts, and when, is unmeasured
//! (spec/audio/categories.md, row 5; task A5). `FMODAudio` is the handle a play call returns: it stops, asks and sets
//! the volume of the one sound it stands for.

use std::rc::Rc;

use pz_audio::{SoundId, StopMode};
use pz_lua::{ClassDef, Exception, Return};

use super::super::builder::{ClassBuilder, Ctx};
use super::super::host::Host;
use super::super::target::Target;
use super::{BOOLEAN, FLOAT, INT, TEXT, class, nothing};

pub fn classes(host: &Rc<Host>) -> Vec<ClassDef> {
	vec![ambient_stream_manager(host), audio_handle(host)]
}

fn ambient_stream_manager(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "AmbientStreamManager", "zombie.AmbientStreamManager")
		.method("isParameterInsideTrue", &[], "boolean", |_| {
			Ok(Return::Bool(false))
		})
		.method("addAmbient", &[TEXT, INT, INT, INT, FLOAT], "void", |_| {
			nothing()
		})
		.method(
			"addAmbientEmitter",
			&[FLOAT, FLOAT, INT, TEXT],
			"void",
			|_| nothing(),
		)
		.method(
			"addDaytimeAmbientEmitter",
			&[FLOAT, FLOAT, INT, TEXT],
			"void",
			|_| nothing(),
		)
		.method(
			"addBlend",
			&[TEXT, FLOAT, BOOLEAN, BOOLEAN, BOOLEAN, BOOLEAN],
			"void",
			|_| nothing(),
		)
		.method("addRandomAmbient", &[], "void", |_| nothing())
		.method("addRandomAmbient", &[BOOLEAN], "void", |_| nothing())
		.method("checkHaveElectricity", &[], "void", |_| nothing())
		.method("doAlarm", &[class("RoomDef")], "void", |_| nothing())
		.method("doGunEvent", &[], "void", |_| nothing())
		.method("doOneShotAmbients", &[], "void", |_| nothing())
		.method("handleThunderEvent", &[INT, INT], "void", |_| nothing())
		.method("init", &[], "void", |_| nothing())
		.method("stop", &[], "void", |_| nothing())
		.method("update", &[], "void", |_| nothing())
		.build()
}

/// The sound id the handle the method was called on stands for.
fn this_sound(c: &Ctx<'_, '_>) -> Result<SoundId, Exception> {
	match c.this()? {
		Target::Audio(raw) => Ok(SoundId::from_raw(raw)),
		_ => Err(Exception("not a sound handle".to_owned())),
	}
}

fn audio_handle(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "FMODAudio", "fmod.fmod.FMODAudio")
		.method("isPlaying", &[], "boolean", |c| {
			let id = this_sound(c)?;
			Ok(Return::Bool(
				c.host.sound().with_backend(|b| b.is_playing(id)),
			))
		})
		.method("stop", &[], "void", |c| {
			let id = this_sound(c)?;
			c.host
				.sound()
				.with_backend(|b| b.stop(id, StopMode::Immediate));
			nothing()
		})
		.method("setVolume", &[FLOAT], "void", |c| {
			let (id, volume) = (this_sound(c)?, c.float32(0));
			c.host.sound().with_backend(|b| b.set_volume(id, volume));
			nothing()
		})
		.build()
}
