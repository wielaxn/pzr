//! The Lua class `zombie.enums.CharacterActionAnims`: the objects that stand for the members of the enum.

use std::rc::Rc;

use pz_lua::ClassDef;

use crate::support::enum_classes::enum_class;
use crate::support::enums::EnumClass;
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.enums.CharacterActionAnims";

pub fn build(host: &Rc<Host>) -> ClassDef {
	enum_class(host, EnumClass::CharacterActionAnims)
}
