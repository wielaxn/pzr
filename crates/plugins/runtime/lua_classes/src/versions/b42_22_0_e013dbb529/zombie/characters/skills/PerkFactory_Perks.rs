//! The Lua class `zombie.characters.skills.PerkFactory$Perks`: the table `Perks`, which holds the members of `Perk`
//! (put there at install by `SimApi::install`).

use std::rc::Rc;

use pz_lua::ClassDef;

use crate::support::enums::EnumClass;
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.characters.skills.PerkFactory$Perks";

pub fn build(_host: &Rc<Host>) -> ClassDef {
	ClassDef::new(EnumClass::Perk.table_name(), LONG_NAME)
}
