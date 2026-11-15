//! The Lua class `zombie.characters.WornItems.WornItems`: the clothes a character wears, a list of body locations with the item worn at each. The survivor
//! description's list is the one of the character that holds its clothes (see `SurvivorDesc`).

use std::rc::Rc;

use pz_lua::ClassDef;

use crate::support::host::Host;
use crate::support::worn_list_members::worn_list_class;

pub const LONG_NAME: &str = "zombie.characters.WornItems.WornItems";
pub const CLASS_NAME: &str = "WornItems";

pub fn build(host: &Rc<Host>) -> ClassDef {
	worn_list_class(host, CLASS_NAME, LONG_NAME)
}
