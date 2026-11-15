//! The Lua class `zombie.audio.GameSound`.
//!
//! `GameSounds` and `GameSound`: the sound scripts as Lua sees them (names, categories, loops, the player's volume per
//! sound), read from the host's sound table (spec/data/sounds.md).
//!
//! Stand-ins: the options file of per-sound volumes (`loadINI`, `saveINI`) is accepted and does nothing (task A8);
//! `getRandomClip` stays a placeholder because the clip class is not part of this surface yet.

use std::rc::Rc;

use pz_audio::logic::catalogue::EVENT_PATH_PREFIX;
use pz_lua::{ClassDef, Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::host::Host;
use crate::support::params::{BOOLEAN, FLOAT, TEXT, nothing};
use crate::support::target::Target;

pub const LONG_NAME: &str = "zombie.audio.GameSound";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "GameSound", LONG_NAME)
		.describe(|host, target| match target {
			Target::GameSound(number) => host.sound().game_sound_name(number),
			_ => String::new(),
		})
		.method("getName", &[], "String", |c| Ok(Return::Text(this_name(c)?)))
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
				script.clips.iter().filter_map(|clip| clip.distance_max).max().unwrap_or(0)
			});
			Ok(Return::Float(farthest.unwrap_or(0) as f32))
		})
		.method("numClipsUsingParameter", &[BOOLEAN, TEXT], "int", |c| {
			let (name, parameter) = (this_name(c)?, c.text(1)?);
			let table = c.host.sound().table();
			let events: Vec<String> = table
				.get(&name)
				.map(|script| script.clips.iter().filter_map(|c| c.event.clone()).collect())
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

/// The name of the sound script the method was called on.
fn this_name(c: &Ctx<'_, '_>) -> Result<String, Exception> {
	match c.this()? {
		Target::GameSound(number) => Ok(c.host.sound().game_sound_name(number)),
		_ => Err(Exception("not a game sound".to_owned())),
	}
}
