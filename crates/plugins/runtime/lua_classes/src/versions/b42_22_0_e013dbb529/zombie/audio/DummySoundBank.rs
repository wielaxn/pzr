//! The Lua class `zombie.audio.DummySoundBank`.
//!
//! `FMODSoundBank` and `DummySoundBank`: the tables of voices and footstep sets by alias, and the loader that fills them.
//!
//! The shipped Lua fills the bank when the sound banks load: it calls `addVoice` and `addFootstep` (14 voices and 2 footstep
//! sets in the pinned build, spec/audio/lua-audio-api.md S4). The engine side later picks a voice or a footstep sound
//! through [`SoundHost::voice`] and [`SoundHost::footstep`]. The objects `getVoice` and `getFootstep` return are plain
//! Lua tables of the entry's fields: the shapes of the original's voice and footstep objects are unmeasured.

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::builder::ClassBuilder;
use crate::support::host::Host;
use crate::support::params::{FLOAT, TEXT, nothing};

pub const LONG_NAME: &str = "zombie.audio.DummySoundBank";

/// The bank that takes everything and keeps nothing (what a host with no sound hands out).
pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "DummySoundBank", LONG_NAME)
		.method("addVoice", &[TEXT, TEXT, FLOAT], "void", |_| nothing())
		.method("addFootstep", &[TEXT, TEXT, TEXT, TEXT, TEXT], "void", |_| nothing())
		.method("getVoice", &[TEXT], "FMODVoice", |_| Ok(Return::Null))
		.method("getFootstep", &[TEXT], "FMODFootstep", |_| Ok(Return::Null))
		.build()
}
