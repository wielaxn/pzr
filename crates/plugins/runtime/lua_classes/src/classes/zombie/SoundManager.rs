//! The Lua class `zombie.SoundManager`.
//!
//! `SoundManager`: the client's sound hub (UI sounds, music, sounds at a square, volumes, pause).
//!
//! The music calls keep the name and state a script gave and make no sound: the music is one adaptive event driven by the
//! engine's director, and when the director starts which track is unmeasured (spec/audio/categories.md, row 7).

use std::path::Path;
use std::rc::Rc;

use pz_audio::{MusicState, SoundId, Vec3};
use pz_lua::{ClassDef, Exception, ParamType, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::host::Host;
use crate::support::params::{BOOLEAN, FLOAT, INT, LONG, TEXT, class, nothing};
use crate::support::sound::emitter_class::play_on_emitter;
use crate::support::sound::state::{UI_EMITTER, WORLD_EMITTER};
use crate::support::sound::{audio_return, clip_picker, id_return, place_of};
use crate::support::target::Target;

pub const LONG_NAME: &str = "zombie.SoundManager";

pub fn build(host: &Rc<Host>) -> ClassDef {
	let b = ClassBuilder::new(host, "SoundManager", LONG_NAME);
	let b = ui_sounds(b);
	let b = volumes(b);
	let b = pausing(b);
	let b = music(b);
	let b = sounds_at_a_square(b);
	let b = sounds_on_the_screen(b);
	engine_calls(b).build()
}

/// The group loose sound files play in when a script gives only a file name.
const LOOSE_FILE_GROUP: &str = "Primary";

fn ui_sounds(b: ClassBuilder) -> ClassBuilder {
	b.method("playUISound", &[TEXT], "long", |c| {
		if c.host.sound().mix().ui_muted {
			return Ok(id_return(None));
		}
		// a nil or empty name starts nothing and gives 0 (spec/audio/ui.md UA8)
		let name = c.text(0).unwrap_or_default();
		Ok(id_return(play_ui_sound(c, name)))
	})
	.method("stopUISound", &[LONG], "void", |c| {
		c.host.sound().request_ui_stop(SoundId::from_raw(c.int(0) as u64));
		nothing()
	})
	.method("isPlayingUISound", &[TEXT], "boolean", |c| {
		let name = c.text(0)?;
		let playing = c.host.sound().with_emitter(UI_EMITTER, |slot, backend, _| {
			slot.emitter.is_playing_name(&*backend, name)
		});
		Ok(Return::Bool(playing.unwrap_or(false)))
	})
	.method("isPlayingUISound", &[LONG], "boolean", |c| {
		let id = SoundId::from_raw(c.int(0) as u64);
		let playing = c
			.host
			.sound()
			.with_emitter(UI_EMITTER, |slot, backend, _| slot.emitter.is_playing(&*backend, id));
		Ok(Return::Bool(playing.unwrap_or(false)))
	})
	.method("setUiSoundMuted", &[BOOLEAN], "void", |c| {
		c.host.sound().mix_mut().ui_muted = c.bool(0);
		nothing()
	})
	.method("isUiSoundMuted", &[], "boolean", |c| Ok(Return::Bool(c.host.sound().mix().ui_muted)))
	.method("getUIEmitter", &[], "FMODSoundEmitter", |c| {
		let world = c.host.world()?;
		Ok(c.host.object(&world, Target::SoundEmitter(UI_EMITTER)))
	})
}

/// Starts a UI sound: on the screen in the menus, from the listener's place and facing while a game is on.
fn play_ui_sound(
	c: &Ctx<'_, '_>,
	name: &str,
) -> Option<SoundId> {
	let mut pick = clip_picker(c.host);
	c.host.sound().play_ui_sound(name, &mut pick)
}

/// The volumes are kept between 0 and 1 and read back as set. What they do to the mix (which volume handle each moves)
/// is task A8.
fn volumes(b: ClassBuilder) -> ClassBuilder {
	b.method("getSoundVolume", &[], "float", |c| {
		Ok(Return::Float(c.host.sound().mix().sound_volume))
	})
	.method("setSoundVolume", &[FLOAT], "void", |c| {
		c.host.sound().mix_mut().sound_volume = volume_in_range(c);
		nothing()
	})
	.method("getMusicVolume", &[], "float", |c| {
		Ok(Return::Float(c.host.sound().mix().music_volume))
	})
	.method("setMusicVolume", &[FLOAT], "void", |c| {
		c.host.sound().mix_mut().music_volume = volume_in_range(c);
		nothing()
	})
	.method("getAmbientVolume", &[], "float", |c| {
		Ok(Return::Float(c.host.sound().mix().ambient_volume))
	})
	.method("setAmbientVolume", &[FLOAT], "void", |c| {
		c.host.sound().mix_mut().ambient_volume = volume_in_range(c);
		nothing()
	})
	.method("getVehicleEngineVolume", &[], "float", |c| {
		Ok(Return::Float(c.host.sound().mix().vehicle_engine_volume))
	})
	.method("setVehicleEngineVolume", &[FLOAT], "void", |c| {
		c.host.sound().mix_mut().vehicle_engine_volume = volume_in_range(c);
		nothing()
	})
}

fn volume_in_range(c: &Ctx<'_, '_>) -> f32 {
	c.float32(0).clamp(0.0, 1.0)
}

fn pausing(b: ClassBuilder) -> ClassBuilder {
	b.method("pauseSoundAndMusic", &[], "void", |c| pause(c, true))
		.method("pauseSoundAndMusic", &[BOOLEAN], "void", |c| pause(c, true))
		.method("resumeSoundAndMusic", &[], "void", |c| pause(c, false))
}

/// Pauses or resumes the game's own sound and moves the music's state (spec/audio/ui.md UA22).
fn pause(
	c: &Ctx<'_, '_>,
	paused: bool,
) -> Result<Return, Exception> {
	c.host.sound().pause_game_sound(paused);
	nothing()
}

fn music(b: ClassBuilder) -> ClassBuilder {
	b.method("playMusic", &[TEXT], "void", start_music)
		.method("playMusicNonTriggered", &[TEXT, FLOAT], "void", start_music)
		.method("DoMusic", &[TEXT, BOOLEAN], "void", start_music)
		.method("stopMusic", &[TEXT], "void", |c| {
			let name = c.text(0)?.to_owned();
			let mut mix = c.host.sound().mix_mut();
			if mix.music_playing.as_deref() == Some(name.as_str()) {
				mix.music_playing = None;
			}
			nothing()
		})
		.method("FadeOutMusic", &[TEXT, INT], "void", |c| {
			let name = c.text(0)?.to_owned();
			let mut mix = c.host.sound().mix_mut();
			if mix.music_playing.as_deref() == Some(name.as_str()) {
				mix.music_playing = None;
			}
			nothing()
		})
		.method("StopMusic", &[], "void", |c| {
			c.host.sound().mix_mut().music_playing = None;
			nothing()
		})
		.method("IsMusicPlaying", &[], "boolean", music_is_playing)
		.method("isPlayingMusic", &[], "boolean", music_is_playing)
		.method("getCurrentMusicName", &[], "String", |c| {
			let mix = c.host.sound().mix();
			Ok(Return::Text(mix.music_playing.clone().unwrap_or_default()))
		})
		.method("getCurrentMusicLibrary", &[], "String", |_| Ok(Return::Text(String::new())))
		.method("getMusicPosition", &[], "float", |_| Ok(Return::Float(0.0)))
		.method("setMusicState", &[TEXT], "void", |c| {
			let name = c.text(0)?.to_owned();
			if let Some(state) = MusicState::from_name(&name) {
				c.host.sound().set_music_state(state);
			}
			c.host.sound().mix_mut().music_state = name;
			nothing()
		})
		.method("setMusicWakeState", &[class("IsoPlayer"), TEXT], "void", |_| nothing())
}

fn start_music(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	c.host.sound().mix_mut().music_playing = Some(c.text(0)?.to_owned());
	nothing()
}

fn music_is_playing(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	Ok(Return::Bool(c.host.sound().mix().music_playing.is_some()))
}

/// The sound at a square plays in the world where the square is. The numbers after the square are not applied (what
/// they mean is unmeasured, spec S6).
fn sounds_at_a_square(b: ClassBuilder) -> ClassBuilder {
	let square = || class("IsoGridSquare");
	let three = [FLOAT, FLOAT, FLOAT];
	let with_loop: Vec<ParamType> = [&[TEXT, BOOLEAN, square()][..], &three, &[BOOLEAN]].concat();
	let plain: Vec<ParamType> = [&[TEXT, square()][..], &three, &[BOOLEAN]].concat();
	let with_range: Vec<ParamType> = [&[TEXT, square()][..], &three, &[INT, BOOLEAN]].concat();
	let by_whole_numbers = [TEXT, BOOLEAN, INT, INT, INT, FLOAT, FLOAT, FLOAT, BOOLEAN];
	b.method("PlayWorldSound", &with_loop, "Audio", |c| sound_at_square(c, 2, false))
		.method("PlayWorldSound", &plain, "Audio", |c| sound_at_square(c, 1, false))
		.method("PlayWorldSound", &with_range, "Audio", |c| sound_at_square(c, 1, false))
		.method("PlayWorldSoundWav", &with_loop, "Audio", |c| sound_at_square(c, 2, true))
		.method("PlayWorldSoundWav", &plain, "Audio", |c| sound_at_square(c, 1, true))
		.method("PlayWorldSoundWav", &with_range, "void", |c| {
			sound_at_square(c, 1, true)?;
			nothing()
		})
		.method("PlayWorldSoundImpl", &by_whole_numbers, "Audio", |c| {
			let at = Vec3::new(c.int(2) as f32, c.int(3) as f32, c.int(4) as f32);
			play_at(c, Some(at), false)
		})
}

fn sound_at_square(
	c: &Ctx<'_, '_>,
	square_index: usize,
	loose_file: bool,
) -> Result<Return, Exception> {
	let at = place_of(c, square_index)?;
	play_at(c, at, loose_file)
}

/// Plays the sound the call names at `at` (on the screen when there is no place) and hands back its handle.
fn play_at(
	c: &Ctx<'_, '_>,
	at: Option<Vec3>,
	loose_file: bool,
) -> Result<Return, Exception> {
	let name = c.text(0)?;
	let id = if loose_file {
		Some(play_loose_file(c, name))
	} else {
		play_on_emitter(c, WORLD_EMITTER, name, at)
	};
	audio_return(c.host, id)
}

fn play_loose_file(
	c: &Ctx<'_, '_>,
	file: &str,
) -> SoundId {
	c.host
		.sound()
		.with_backend(|backend| backend.play_stream(Path::new(file), LOOSE_FILE_GROUP, false))
}

fn sounds_on_the_screen(b: ClassBuilder) -> ClassBuilder {
	b.method("PlaySound", &[TEXT, BOOLEAN, FLOAT], "Audio", play_script_on_screen)
		.method("PlaySound", &[TEXT, BOOLEAN, FLOAT, FLOAT], "Audio", play_script_on_screen)
		.method("PlaySoundEvenSilent", &[TEXT, BOOLEAN, FLOAT], "Audio", play_script_on_screen)
		.method("PlayJukeboxSound", &[TEXT, BOOLEAN, FLOAT], "Audio", play_script_on_screen)
		.method("PlaySoundWav", &[TEXT, BOOLEAN, FLOAT], "Audio", |c| {
			audio_return(c.host, Some(play_loose_file(c, c.text(0)?)))
		})
		.method("PlaySoundWav", &[TEXT, BOOLEAN, FLOAT, FLOAT], "Audio", |c| {
			audio_return(c.host, Some(play_loose_file(c, c.text(0)?)))
		})
		.method("PlaySoundWav", &[TEXT, INT, BOOLEAN, FLOAT], "Audio", |c| {
			audio_return(c.host, Some(play_loose_file(c, c.text(0)?)))
		})
		.method("playAmbient", &[TEXT], "void", |c| {
			play_script_on_screen(c)?;
			nothing()
		})
		.method("playNightAmbient", &[TEXT], "void", |c| {
			play_script_on_screen(c)?;
			nothing()
		})
}

fn play_script_on_screen(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	let id = play_on_emitter(c, UI_EMITTER, c.text(0)?, None);
	audio_return(c.host, id)
}

/// Calls the engine makes itself or that need no sound here: they are accepted and do nothing.
fn engine_calls(b: ClassBuilder) -> ClassBuilder {
	let impact = [class("IsoGridSquare"), class("AmmoType")];
	let material = [class("IsoGridSquare"), class("MaterialType")];
	let impact_material = [class("IsoGridSquare"), class("AmmoType"), class("MaterialType")];
	b.method("playImpactSound", &impact, "void", |_| nothing())
		.method("playImpactSound", &impact_material, "void", |_| nothing())
		.method("playDamageSound", &material, "void", |_| nothing())
		.method("playDestructionSound", &material, "void", |_| nothing())
		.method("CacheSound", &[TEXT], "void", |_| nothing())
		.method("Purge", &[], "void", |_| nothing())
		.method("Update", &[], "void", |_| nothing())
		.method("CheckDoMusic", &[], "void", |_| nothing())
		.method("debugScriptSounds", &[], "void", |_| nothing())
		.method("dumpEventInstancesToTextFile", &[], "void", |_| nothing())
		.method("stop", &[], "void", |c| {
			c.host.sound().stop_every_sound();
			nothing()
		})
		.method("isRemastered", &[], "boolean", |_| Ok(Return::Bool(false)))
		.method("isListenerInRange", &[FLOAT, FLOAT, FLOAT], "boolean", |_| Ok(Return::Bool(true)))
		.method("getAmbientPieces", &[], "ArrayList", |_| Ok(Return::Array(Vec::new())))
		.method("registerEmitter", &[class("BaseSoundEmitter")], "void", |_| nothing())
		.method("unregisterEmitter", &[class("BaseSoundEmitter")], "void", |_| nothing())
}
