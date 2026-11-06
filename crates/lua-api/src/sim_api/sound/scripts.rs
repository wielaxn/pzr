//! `GameSounds` and `GameSound`: the sound scripts as Lua sees them (names, categories, loops, the player's volume per
//! sound), read from the host's sound table (spec/data/sounds.md).
//!
//! Stand-ins: the options file of per-sound volumes (`loadINI`, `saveINI`) is accepted and does nothing (task A8);
//! `getRandomClip` stays a placeholder because the clip class is not part of this surface yet.

use std::rc::Rc;

use pz_audio::catalogue::EVENT_PATH_PREFIX;
use pz_lua::{ClassDef, Exception, Return};

use super::super::builder::{ClassBuilder, Ctx};
use super::super::host::Host;
use super::super::target::Target;
use super::emitter::play_on_emitter;
use super::state::UI_EMITTER;
use super::{BOOLEAN, FLOAT, TEXT, class, nothing};

pub fn classes(host: &Rc<Host>) -> Vec<ClassDef> {
	vec![game_sounds(host), game_sound(host)]
}

fn game_sound_object(c: &Ctx<'_, '_>, name: &str) -> Result<Return, Exception> {
	let number = c.host.sound().game_sound_number(name);
	let world = c.host.world()?;
	Ok(c.host.object(&world, Target::GameSound(number)))
}

fn game_sounds(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "GameSounds", "zombie.GameSounds")
		.static_fn("isKnownSound", &[TEXT], "boolean", |c| {
			Ok(Return::Bool(c.host.sound().table().is_known(c.text(0)?)))
		})
		.static_fn("getCategories", &[], "ArrayList", |c| {
			let table = c.host.sound().table();
			let names = table.categories().into_iter();
			Ok(Return::Array(
				names.map(|name| Return::Text(name.to_owned())).collect(),
			))
		})
		.static_fn("getSoundsInCategory", &[TEXT], "ArrayList", |c| {
			let table = c.host.sound().table();
			let names = table.sounds_in_category(c.text(0)?).into_iter();
			Ok(Return::Array(
				names.map(|name| Return::Text(name.to_owned())).collect(),
			))
		})
		.static_fn("getSound", &[TEXT], "GameSound", |c| {
			let name = c.text(0)?;
			if !c.host.sound().table().is_known(name) {
				return Ok(Return::Null);
			}
			game_sound_object(c, name)
		})
		.static_fn("getOrCreateSound", &[TEXT], "GameSound", |c| {
			game_sound_object(c, c.text(0)?)
		})
		.static_fn("previewSound", &[TEXT], "void", |c| {
			let id = play_on_emitter(c, UI_EMITTER, c.text(0)?, None);
			c.host
				.sound()
				.set_preview(id.unwrap_or(pz_audio::SoundId::NONE));
			nothing()
		})
		.static_fn("isPreviewPlaying", &[], "boolean", |c| {
			let id = c.host.sound().preview();
			Ok(Return::Bool(
				c.host.sound().with_backend(|b| b.is_playing(id)),
			))
		})
		.static_fn("stopPreview", &[], "void", |c| {
			let id = c.host.sound().preview();
			c.host
				.sound()
				.with_backend(|b| b.stop(id, pz_audio::StopMode::Immediate));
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

/// The name of the sound script the method was called on.
fn this_name(c: &Ctx<'_, '_>) -> Result<String, Exception> {
	match c.this()? {
		Target::GameSound(number) => Ok(c.host.sound().game_sound_name(number)),
		_ => Err(Exception("not a game sound".to_owned())),
	}
}

fn game_sound(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "GameSound", "zombie.audio.GameSound")
		.describe(|host, target| match target {
			Target::GameSound(number) => host.sound().game_sound_name(number),
			_ => String::new(),
		})
		.method("getName", &[], "String", |c| {
			Ok(Return::Text(this_name(c)?))
		})
		.method("getCategory", &[], "String", |c| {
			let name = this_name(c)?;
			let table = c.host.sound().table();
			let category = table.get(&name).map(|script| script.category.clone());
			Ok(Return::Text(category.unwrap_or_default()))
		})
		.method("getMasterName", &[], "String", |c| {
			let name = this_name(c)?;
			let table = c.host.sound().table();
			let master = table.get(&name).map(|script| script.master.name());
			Ok(Return::Text(master.unwrap_or_default().to_owned()))
		})
		.method("isLooped", &[], "boolean", |c| {
			let name = this_name(c)?;
			let looped = c.host.sound().table().get(&name).map(|s| s.looped);
			Ok(Return::Bool(looped.unwrap_or(false)))
		})
		.method("getUserVolume", &[], "float", |c| {
			Ok(Return::Float(c.host.sound().user_volume(&this_name(c)?)))
		})
		.method("setUserVolume", &[FLOAT], "void", |c| {
			c.host.sound().set_user_volume(&this_name(c)?, c.float32(0));
			nothing()
		})
		.method("reset", &[], "void", |c| {
			c.host.sound().set_user_volume(&this_name(c)?, 1.0);
			nothing()
		})
		.method("getMaxDistanceOfClips", &[], "float", |c| {
			let name = this_name(c)?;
			let table = c.host.sound().table();
			let farthest = table.get(&name).map(|script| {
				script
					.clips
					.iter()
					.filter_map(|clip| clip.distance_max)
					.max()
					.unwrap_or(0)
			});
			Ok(Return::Float(farthest.unwrap_or(0) as f32))
		})
		.method("numClipsUsingParameter", &[BOOLEAN, TEXT], "int", |c| {
			let (name, parameter) = (this_name(c)?, c.text(1)?);
			let table = c.host.sound().table();
			let events: Vec<String> = table
				.get(&name)
				.map(|script| {
					script
						.clips
						.iter()
						.filter_map(|c| c.event.clone())
						.collect()
				})
				.unwrap_or_default();
			let count = c.host.sound().with_backend(|backend| {
				events
					.iter()
					.filter_map(|event| backend.event_info(&format!("{EVENT_PATH_PREFIX}{event}")))
					.filter(|info| info.parameters.iter().any(|p| p.name == parameter))
					.count()
			});
			Ok(Return::Int(count as i64))
		})
		.build()
}
