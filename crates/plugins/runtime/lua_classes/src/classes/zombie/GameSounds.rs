//! The Lua class `zombie.GameSounds`.
//!
//! `GameSounds` and `GameSound`: the sound scripts as Lua sees them (names, categories, loops, the player's volume per
//! sound), read from the host's sound table (spec/data/sounds.md).
//!
//! Stand-ins: the options file of per-sound volumes (`loadINI`, `saveINI`) is accepted and does nothing (task A8);
//! `getRandomClip` stays a placeholder because the clip class is not part of this surface yet.

use std::rc::Rc;

use pz_lua::{ClassDef, Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::host::Host;
use crate::support::params::{BOOLEAN, TEXT, class, nothing};
use crate::support::sound::emitter_class::play_on_emitter;
use crate::support::sound::state::UI_EMITTER;
use crate::support::target::Target;

pub const LONG_NAME: &str = "zombie.GameSounds";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "GameSounds", LONG_NAME)
		.static_fn("isKnownSound", &[TEXT], "boolean", |c| {
			Ok(Return::Bool(c.host.sound().table().is_known(c.text(0)?)))
		})
		.static_fn("getCategories", &[], "ArrayList", |c| {
			let table = c.host.sound().table();
			let names = table.categories().into_iter();
			Ok(Return::Array(names.map(|name| Return::Text(name.to_owned())).collect()))
		})
		.static_fn("getSoundsInCategory", &[TEXT], "ArrayList", |c| {
			let table = c.host.sound().table();
			let names = table.sounds_in_category(c.text(0)?).into_iter();
			Ok(Return::Array(names.map(|name| Return::Text(name.to_owned())).collect()))
		})
		.static_fn("getSound", &[TEXT], "GameSound", |c| {
			let name = c.text(0)?;
			if !c.host.sound().table().is_known(name) {
				return Ok(Return::Null);
			}
			game_sound_object(c, name)
		})
		.static_fn("getOrCreateSound", &[TEXT], "GameSound", |c| game_sound_object(c, c.text(0)?))
		.static_fn("previewSound", &[TEXT], "void", |c| {
			let id = play_on_emitter(c, UI_EMITTER, c.text(0)?, None);
			c.host.sound().set_preview(id.unwrap_or(pz_audio::SoundId::NONE));
			nothing()
		})
		.static_fn("isPreviewPlaying", &[], "boolean", |c| {
			let id = c.host.sound().preview();
			Ok(Return::Bool(c.host.sound().with_backend(|b| b.is_playing(id))))
		})
		.static_fn("stopPreview", &[], "void", |c| {
			let id = c.host.sound().preview();
			c.host.sound().with_backend(|b| b.stop(id, pz_audio::StopMode::Immediate));
			nothing()
		})
		.static_fn("loadINI", &[], "void", |_| nothing())
		.static_fn("saveINI", &[], "void", |_| nothing())
		.static_fn("Reset", &[], "void", |_| nothing())
		.static_fn("ScriptsLoaded", &[], "void", |_| nothing())
		.static_fn("addSound", &[class("GameSound")], "void", |_| nothing())
		.static_fn("fix3DListenerPosition", &[BOOLEAN], "void", |_| nothing())
		.build()
}

fn game_sound_object(
	c: &Ctx<'_, '_>,
	name: &str,
) -> Result<Return, Exception> {
	let number = c.host.sound().game_sound_number(name);
	let world = c.host.world()?;
	Ok(c.host.object(&world, Target::GameSound(number)))
}
