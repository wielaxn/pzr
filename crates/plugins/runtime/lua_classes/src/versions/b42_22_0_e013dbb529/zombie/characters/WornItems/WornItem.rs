//! The Lua class `zombie.characters.WornItems.WornItem`: one entry of the worn clothes, a body location and the item worn there.

use std::rc::Rc;

use pz_lua::ClassDef;

use crate::support::host::Host;
use crate::support::worn_list_members::worn_entry_class;

pub const LONG_NAME: &str = "zombie.characters.WornItems.WornItem";
pub const CLASS_NAME: &str = "WornItem";

pub fn build(host: &Rc<Host>) -> ClassDef {
	worn_entry_class(host, CLASS_NAME, LONG_NAME)
}
