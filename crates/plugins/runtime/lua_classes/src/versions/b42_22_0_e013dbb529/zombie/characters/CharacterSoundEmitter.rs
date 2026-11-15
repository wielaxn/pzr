//! The Lua class `zombie.characters.CharacterSoundEmitter`.

use std::rc::Rc;

use pz_lua::ClassDef;

use crate::support::host::Host;
use crate::support::sound::emitter_class::emitter_class;

pub const LONG_NAME: &str = "zombie.characters.CharacterSoundEmitter";

pub fn build(host: &Rc<Host>) -> ClassDef {
	emitter_class(host, "CharacterSoundEmitter", LONG_NAME)
}
