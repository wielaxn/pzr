//! The state and the helpers behind the Lua sound surface: `getSoundManager()`, the emitters, `getFMODSoundBank()`, the sound script
//! classes and the global sound functions, over the `pz-audio` backend the host holds (spec/audio/lua-audio-api.md; design
//! docs/design/audio.md, task A6). The classes themselves are files of `classes/`.
//!
//! What is implemented for real: ids (the `long` a play call returns is the backend's [`SoundId`]), play and stop by id
//! and by name, positions, volume, pitch, parameters by name, UI sounds, sounds at a square, the voice and footstep
//! tables and their loader, and the sound script queries. What the specs leave open (return values of stop calls,
//! music, the ambience calls, `playServerSound`) behaves sensibly and is listed in `docs/plans/agent-queue.md` as waiting
//! for the audio trace specs (task A5). World noise (`WorldSoundManager`, `addSound`) is simulation and radio belongs to
//! the radio rules: neither is here (spec S5).
//!
//! - [`state`]: [`SoundHost`], the backend and the tables behind every call.
//! - [`emitter_class`]: the maker of the two emitter classes. [`bank_loader`]: the loader that fills the voice and footstep banks.

pub mod bank_loader;
pub mod emitter_class;
pub mod state;

use pz_audio::{SoundId, Vec3};
use pz_lua::{Exception, Return};

use super::builder::{ClassBuilder, Ctx};
use super::host::Host;
use super::target::Target;
use state::EmitterClass;
pub use state::SoundHost;
use std::rc::Rc;

pub use bank_loader::{BANK_LOADER_FUNCTION, LoaderRun, run_sound_bank_loader};
pub use state::{FootstepSet, Mix, SharedBackend, Voice};

/// The Lua class name of a sound object.
pub(crate) fn class_of(
	sound: &SoundHost,
	target: Target,
) -> &'static str {
	match target {
		Target::SoundManager => "SoundManager",
		Target::SoundBank => "FMODSoundBank",
		Target::DummySoundBank => "DummySoundBank",
		Target::AmbientStreamManager => "AmbientStreamManager",
		Target::SoundEmitter(slot) => match sound.emitter_class(slot) {
			EmitterClass::Plain => "FMODSoundEmitter",
			EmitterClass::Character => "CharacterSoundEmitter",
		},
		Target::Audio(_) => "FMODAudio",
		Target::GameSound(_) => "GameSound",
		_ => "Object",
	}
}

/// What a play call hands back to Lua: the sound's id, or 0 when nothing started (the failure value is unconfirmed,
/// spec S6).
pub(crate) fn id_return(id: Option<SoundId>) -> Return {
	Return::Int(id.unwrap_or(SoundId::NONE).raw() as i64)
}

/// The sound a play call started as a handle object, or nil when nothing started.
pub(crate) fn audio_return(
	host: &Host,
	id: Option<SoundId>,
) -> Result<Return, Exception> {
	let Some(id) = id else {
		return Ok(Return::Null);
	};
	let world = host.world()?;
	Ok(host.object(&world, Target::Audio(id.raw())))
}

/// Where a call's object argument is: a square's corner, or where a character stands. None for an object the sim API
/// has no place for.
pub(crate) fn place_of(
	c: &Ctx<'_, '_>,
	index: usize,
) -> Result<Option<Vec3>, Exception> {
	Ok(match c.target_arg(index)? {
		Some(Target::Square(square)) => {
			Some(Vec3::new(square.x as f32, square.y as f32, square.z as f32))
		}
		Some(target @ (Target::Player(_) | Target::Zombie(_))) => {
			Some(state::vec3(c.host.position(target)))
		}
		_ => None,
	})
}

/// Picks one of `count` clips uniformly at random with the host's own generator (spec data.sounds.parse.001).
pub(crate) fn clip_picker(host: &Host) -> impl FnMut(usize) -> usize + '_ {
	move |count| ((host.next_fraction() * count as f64) as usize).min(count.saturating_sub(1))
}

/// A throwaway class builder for functions that belong to no class.
pub(crate) fn global_builder(host: &Rc<Host>) -> ClassBuilder {
	ClassBuilder::new(host, "SoundGlobals", "SoundGlobals")
}
