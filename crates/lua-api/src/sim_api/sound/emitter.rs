//! The emitter classes: `FMODSoundEmitter` (objects and the interface) and `CharacterSoundEmitter`, the sound source an
//! object or a character owns. Every call goes through the `pz_audio::Emitter` model, which picks the clip of a sound
//! script and starts it through the backend.
//!
//! Stand-ins, waiting for the audio traces (task A5): what the stop calls return (1 for a sound stopped, 0 otherwise);
//! `setTimelinePosition`, which takes a text and is read as a number of milliseconds; `stopOrTriggerSound`, which fades the
//! sound out (it does not look for a sustain point); `set3D`, `randomStart` and `setPlayRemoteEvents`, which are accepted.

use std::rc::Rc;

use pz_audio::{SoundId, StopMode, Vec3};
use pz_lua::{ClassDef, Exception, MethodDef, Return};

use super::super::builder::{ClassBuilder, Ctx};
use super::super::host::Host;
use super::super::target::Target;
use super::state::{EmitterClass, vec3};
use super::{BOOLEAN, FLOAT, INT, LONG, TEXT, class, clip_picker, id_return, nothing, place_of};

pub fn classes(host: &Rc<Host>) -> Vec<ClassDef> {
	vec![
		emitter_class(host, "FMODSoundEmitter", "fmod.fmod.FMODSoundEmitter"),
		emitter_class(
			host,
			"CharacterSoundEmitter",
			"zombie.characters.CharacterSoundEmitter",
		),
	]
}

/// `getEmitter` for characters.
pub fn character_getters(host: &Rc<Host>) -> Vec<MethodDef> {
	ClassBuilder::new(host, "Getters", "Getters")
		.method("getEmitter", &[], "CharacterSoundEmitter", |c| {
			let owner = c.this()?;
			let slot = c.host.sound().emitter_of(owner, EmitterClass::Character);
			let world = c.host.world()?;
			Ok(c.host.object(&world, Target::SoundEmitter(slot)))
		})
		.build()
		.methods
}

/// The instance methods `CharacterSoundEmitter` has in the oracle's API list (spec/audio/lua-audio-api.md S1); it has fewer
/// than `FMODSoundEmitter`, and the engine must not show a name the original lacks.
const CHARACTER_EMITTER_METHODS: [&str; 21] = [
	"hasSoundsToStart",
	"hasSustainPoints",
	"isClear",
	"isEmpty",
	"isPlaying",
	"playSound",
	"playSoundImpl",
	"setParameterValueByName",
	"setPitch",
	"setPos",
	"setVolume",
	"stopAll",
	"stopOrTriggerSound",
	"stopOrTriggerSoundByName",
	"stopOrTriggerSoundLocal",
	"stopSound",
	"stopSoundByName",
	"stopSoundDelayRelease",
	"stopSoundLocal",
	"tick",
	"triggerCue",
];

/// The one name only the character emitter has.
const CHARACTER_ONLY_METHOD: &str = "isClear";

fn emitter_class(host: &Rc<Host>, name: &str, long_name: &str) -> ClassDef {
	let b = ClassBuilder::new(host, name, long_name);
	let b = playing(b);
	let b = stopping(b);
	let b = settings(b);
	let b = questions(b);
	if name == "FMODSoundEmitter" {
		let mut class = creation(b).build();
		class.methods.retain(|m| m.name != CHARACTER_ONLY_METHOD);
		return class;
	}
	let mut class = b.build();
	class
		.methods
		.retain(|m| CHARACTER_EMITTER_METHODS.contains(&m.name.as_str()));
	class
}

/// The emitter slot the method was called on.
fn this_slot(c: &Ctx<'_, '_>) -> Result<u32, Exception> {
	match c.this()? {
		Target::SoundEmitter(slot) => Ok(slot),
		_ => Err(Exception("not a sound emitter".to_owned())),
	}
}

/// Plays the sound script `name` on the emitter in `slot`, at `at` when a place is given. An emitter that follows
/// something is first moved to where it is.
pub(super) fn play_on_emitter(
	c: &Ctx<'_, '_>,
	slot: u32,
	name: &str,
	at: Option<Vec3>,
) -> Option<SoundId> {
	let mut pick = clip_picker(c.host);
	c.host
		.sound()
		.with_emitter(slot, |slot, backend, table| {
			if let Some(owner) = slot.owner {
				let place = vec3(c.host.position(owner));
				if slot.emitter.position() != Some(place) {
					slot.emitter.set_position(backend, place);
				}
			}
			match at {
				Some(place) => slot
					.emitter
					.play_sound_at(backend, table, name, place, &mut pick),
				None => slot.emitter.play_sound(backend, table, name, &mut pick),
			}
		})
		.flatten()
}

fn play_here(c: &Ctx<'_, '_>, at: Option<Vec3>) -> Result<Return, Exception> {
	Ok(id_return(play_on_emitter(c, this_slot(c)?, c.text(0)?, at)))
}

fn play_at_object(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	let at = place_of(c, 1)?;
	play_here(c, at)
}

fn playing(b: ClassBuilder) -> ClassBuilder {
	let object = || class("IsoObject");
	let square = || class("IsoGridSquare");
	let character = || class("IsoGameCharacter");
	b.method("playSound", &[TEXT], "long", |c| play_here(c, None))
		.method("playSound", &[TEXT, BOOLEAN], "long", |c| {
			play_here(c, None)
		})
		.method("playSound", &[TEXT, INT, INT, INT], "long", |c| {
			let at = Vec3::new(c.int(1) as f32, c.int(2) as f32, c.int(3) as f32);
			play_here(c, Some(at))
		})
		.method("playSound", &[TEXT, character()], "long", play_at_object)
		.method("playSound", &[TEXT, square()], "long", play_at_object)
		.method("playSound", &[TEXT, object()], "long", play_at_object)
		.method("playSoundImpl", &[TEXT, BOOLEAN, object()], "long", |c| {
			let at = place_of(c, 2)?;
			play_here(c, at)
		})
		.method("playSoundImpl", &[TEXT, square()], "long", play_at_object)
		.method("playSoundImpl", &[TEXT, object()], "long", play_at_object)
		.method("playSoundLooped", &[TEXT], "long", |c| play_here(c, None))
		.method("playSoundLoopedImpl", &[TEXT], "long", |c| {
			play_here(c, None)
		})
		.method("playAmbientSound", &[TEXT], "long", |c| play_here(c, None))
		.method("playAmbientLoopedImpl", &[TEXT], "long", |c| {
			play_here(c, None)
		})
}

fn stopping(b: ClassBuilder) -> ClassBuilder {
	b.method("stopSound", &[LONG], "int", |c| {
		stop_by_id(c, StopMode::Immediate)
	})
	.method("stopSoundDelayRelease", &[LONG], "int", |c| {
		stop_by_id(c, StopMode::Fade)
	})
	.method("stopSoundByName", &[TEXT], "int", |c| {
		let name = c.text(0)?;
		let count = c
			.host
			.sound()
			.with_emitter(this_slot(c)?, |slot, backend, _| {
				slot.emitter
					.stop_sound_by_name(backend, name, StopMode::Immediate)
			});
		Ok(Return::Int(count.unwrap_or(0) as i64))
	})
	.method("stopSoundLocal", &[LONG], "void", |c| {
		stop_by_id(c, StopMode::Immediate)?;
		nothing()
	})
	.method("stopOrTriggerSound", &[LONG], "void", |c| {
		stop_by_id(c, StopMode::Fade)?;
		nothing()
	})
	.method("stopOrTriggerSoundLocal", &[LONG], "void", |c| {
		stop_by_id(c, StopMode::Fade)?;
		nothing()
	})
	.method("stopOrTriggerSoundByName", &[TEXT], "void", |c| {
		let name = c.text(0)?;
		c.host
			.sound()
			.with_emitter(this_slot(c)?, |slot, backend, _| {
				slot.emitter
					.stop_sound_by_name(backend, name, StopMode::Fade)
			});
		nothing()
	})
	.method("stopAll", &[], "void", |c| {
		c.host
			.sound()
			.with_emitter(this_slot(c)?, |slot, backend, _| {
				slot.emitter.stop_all(backend, StopMode::Immediate)
			});
		nothing()
	})
}

fn stop_by_id(c: &Ctx<'_, '_>, mode: StopMode) -> Result<Return, Exception> {
	let id = SoundId::from_raw(c.int(0) as u64);
	let stopped = c
		.host
		.sound()
		.with_emitter(this_slot(c)?, |slot, backend, _| {
			slot.parameters.remove(&id);
			slot.emitter.stop_sound(backend, id, mode)
		});
	Ok(Return::Int(i64::from(stopped.unwrap_or(false))))
}

fn settings(b: ClassBuilder) -> ClassBuilder {
	b.method("setPos", &[FLOAT, FLOAT, FLOAT], "void", |c| {
		let place = Vec3::new(c.float32(0), c.float32(1), c.float32(2));
		c.host
			.sound()
			.with_emitter(this_slot(c)?, |slot, backend, _| {
				slot.emitter.set_position(backend, place)
			});
		nothing()
	})
	.method("setVolume", &[LONG, FLOAT], "void", |c| {
		let (id, volume) = (SoundId::from_raw(c.int(0) as u64), c.float32(1));
		on_owned_sound(c, id, |backend| backend.set_volume(id, volume))
	})
	.method("setVolumeAll", &[FLOAT], "void", |c| {
		let volume = c.float32(0);
		c.host
			.sound()
			.with_emitter(this_slot(c)?, |slot, backend, _| {
				slot.emitter.set_volume_all(backend, volume)
			});
		nothing()
	})
	.method("setPitch", &[LONG, FLOAT], "void", |c| {
		let (id, pitch) = (SoundId::from_raw(c.int(0) as u64), c.float32(1));
		on_owned_sound(c, id, |backend| backend.set_pitch(id, pitch))
	})
	.method(
		"setParameterValueByName",
		&[LONG, TEXT, FLOAT],
		"void",
		|c| {
			let (id, name, value) = (SoundId::from_raw(c.int(0) as u64), c.text(1)?, c.float32(2));
			c.host
				.sound()
				.with_emitter(this_slot(c)?, |slot, backend, _| {
					if slot.emitter.owns(id) {
						backend.set_parameter(id, name, value);
						slot.note_parameter(id, name);
					}
				});
			nothing()
		},
	)
	.method("setTimelinePosition", &[LONG, TEXT], "void", |c| {
		let id = SoundId::from_raw(c.int(0) as u64);
		let Ok(milliseconds) = c.text(1)?.trim().parse::<u32>() else {
			return nothing();
		};
		on_owned_sound(c, id, |backend| backend.set_timeline(id, milliseconds))
	})
	.method("triggerCue", &[LONG], "void", |c| {
		let id = SoundId::from_raw(c.int(0) as u64);
		on_owned_sound(c, id, |backend| backend.key_off(id))
	})
	.method("restart", &[LONG], "boolean", |c| {
		let id = SoundId::from_raw(c.int(0) as u64);
		let owned = c
			.host
			.sound()
			.with_emitter(this_slot(c)?, |slot, backend, _| {
				let owned = slot.emitter.owns(id);
				if owned {
					backend.set_timeline(id, 0);
				}
				owned
			});
		Ok(Return::Bool(owned.unwrap_or(false)))
	})
	.method("set3D", &[LONG, BOOLEAN], "void", |_| nothing())
	.method("randomStart", &[], "void", |_| nothing())
	.method("setPlayRemoteEvents", &[BOOLEAN], "void", |_| nothing())
	.method("clearParameters", &[], "void", |_| nothing())
	.method("tick", &[], "void", |_| nothing())
}

/// Runs a backend call on a sound the emitter in `this` started; any other id is ignored.
fn on_owned_sound(
	c: &Ctx<'_, '_>,
	id: SoundId,
	call: impl FnOnce(&mut dyn pz_audio::SoundBackend),
) -> Result<Return, Exception> {
	c.host
		.sound()
		.with_emitter(this_slot(c)?, |slot, backend, _| {
			if slot.emitter.owns(id) {
				call(backend);
			}
		});
	nothing()
}

fn questions(b: ClassBuilder) -> ClassBuilder {
	b.method("isPlaying", &[TEXT], "boolean", |c| {
		let name = c.text(0)?;
		let playing = c
			.host
			.sound()
			.with_emitter(this_slot(c)?, |slot, backend, _| {
				slot.emitter.is_playing_name(&*backend, name)
			});
		Ok(Return::Bool(playing.unwrap_or(false)))
	})
	.method("isPlaying", &[LONG], "boolean", |c| {
		let id = SoundId::from_raw(c.int(0) as u64);
		let playing = c
			.host
			.sound()
			.with_emitter(this_slot(c)?, |slot, backend, _| {
				slot.emitter.is_playing(&*backend, id)
			});
		Ok(Return::Bool(playing.unwrap_or(false)))
	})
	.method("isEmpty", &[], "boolean", |c| {
		let empty = c
			.host
			.sound()
			.with_emitter(this_slot(c)?, |slot, backend, _| {
				slot.emitter.is_empty(&*backend)
			});
		Ok(Return::Bool(empty.unwrap_or(true)))
	})
	.method("isClear", &[], "boolean", |c| {
		let empty = c
			.host
			.sound()
			.with_emitter(this_slot(c)?, |slot, backend, _| {
				slot.emitter.is_empty(&*backend)
			});
		Ok(Return::Bool(empty.unwrap_or(true)))
	})
	.method("isUsingParameter", &[LONG, TEXT], "boolean", |c| {
		let (id, name) = (SoundId::from_raw(c.int(0) as u64), c.text(1)?);
		let using = c.host.sound().with_emitter(this_slot(c)?, |slot, _, _| {
			slot.is_using_parameter(id, name)
		});
		Ok(Return::Bool(using.unwrap_or(false)))
	})
	.method("hasSoundsToStart", &[], "boolean", |_| {
		Ok(Return::Bool(false))
	})
	.method("hasSustainPoints", &[LONG], "boolean", |_| {
		Ok(Return::Bool(false))
	})
}

/// `FMODSoundEmitter.new()` and the static `update()`.
fn creation(b: ClassBuilder) -> ClassBuilder {
	b.constructor(&[], |c| {
		let slot = c.host.sound().new_free_emitter();
		let world = c.host.world()?;
		Ok(c.host.object(&world, Target::SoundEmitter(slot)))
	})
	.static_fn("update", &[], "void", |_| nothing())
}
