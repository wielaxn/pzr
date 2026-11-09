//! The Lua class `fmod.fmod.FMODSoundEmitter`.

use std::rc::Rc;

use pz_lua::ClassDef;

use crate::support::host::Host;
use crate::support::sound::emitter_class::emitter_class;

pub const LONG_NAME: &str = "fmod.fmod.FMODSoundEmitter";

pub fn build(host: &Rc<Host>) -> ClassDef {
	emitter_class(host, "FMODSoundEmitter", LONG_NAME)
}
