//! The global functions of `SoundGlobals`.
//!
//! The global sound functions: the accessors of the sound objects, `getFMODEventPathList`, pause and resume, and the
//! calls whose argument shapes the specs do not give (`isSoundPlaying`, `stopSound`, `playServerSound`, `sendPlaySound`,
//! `reloadSoundFiles`, `testSound`), which are accepted and do nothing until the traces say what they do (task A5).
//! `getWorldSoundManager`, `addSound`, `AddWorldSound` (world noise, simulation), the radio accessors and the voice-style
//! accessors are not part of this surface; `doLoadSoundbanks` and `SadisticMusicDirectorTick` are the shipped Lua's own.

use std::rc::Rc;

use pz_audio::logic::catalogue::EVENT_PATH_PREFIX;
use pz_lua::{Exception, MethodDef, Overload, Return};

use crate::support::host::Host;
use crate::support::params::{BOOLEAN, nothing};
use crate::support::sound::global_builder;
use crate::support::target::Target;

pub fn functions(host: &Rc<Host>) -> Vec<MethodDef> {
	let b = global_builder(host)
		.static_fn("getSoundManager", &[], "SoundManager", |c| object(c.host, Target::SoundManager))
		.static_fn("getFMODSoundBank", &[], "FMODSoundBank", |c| object(c.host, Target::SoundBank))
		.static_fn("getBaseSoundBank", &[], "DummySoundBank", |c| {
			object(c.host, Target::DummySoundBank)
		})
		.static_fn("getAmbientStreamManager", &[], "AmbientStreamManager", |c| {
			object(c.host, Target::AmbientStreamManager)
		})
		.static_fn("getFMODEventPathList", &[], "ArrayList", |c| {
			let backend = c.host.sound().backend();
			let catalogue = backend.borrow().catalogue();
			let mut paths: Vec<&str> = catalogue
				.events()
				.map(|event| event.path.as_str())
				.filter(|path| path.starts_with(EVENT_PATH_PREFIX))
				.collect();
			paths.sort_unstable();
			Ok(Return::Array(paths.into_iter().map(|path| Return::Text(path.to_owned())).collect()))
		})
		.static_fn("pauseSoundAndMusic", &[], "void", |c| pause(c, true))
		.static_fn("pauseSoundAndMusic", &[BOOLEAN], "void", |c| pause(c, true))
		.static_fn("resumeSoundAndMusic", &[], "void", |c| pause(c, false));
	let mut functions = b.build().statics;
	functions.push(MethodDef::single(
		"isSoundPlaying",
		Overload::any_arguments("boolean", |_| Ok(Return::Bool(false))),
	));
	functions.extend(
		ACCEPTED_CALLS
			.iter()
			.map(|name| MethodDef::single(name, Overload::any_arguments("void", |_| nothing()))),
	);
	functions
}

/// Global functions whose arguments and results are unmeasured.
const ACCEPTED_CALLS: [&str; 5] =
	["stopSound", "playServerSound", "sendPlaySound", "reloadSoundFiles", "testSound"];

fn object(
	host: &Host,
	target: Target,
) -> Result<Return, Exception> {
	let world = host.world()?;
	Ok(host.object(&world, target))
}

fn pause(
	c: &crate::support::builder::Ctx<'_, '_>,
	paused: bool,
) -> Result<Return, Exception> {
	c.host.sound().with_backend(|backend| backend.pause(paused));
	nothing()
}
