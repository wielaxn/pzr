//! The Lua class `zombie.ui.UIElement`: the engine side of every widget the shipped interface Lua builds.
//!
//! `UIElement.new(table)` makes an element linked to the Lua table; the members are the shared element members (spec/ui/element-tree.md).

use std::rc::Rc;

use pz_lua::{ClassDef, ParamType};

use crate::support::client::draw_item_icon::with_item_icon;
use crate::support::client::element_members::{element_text, new_element, with_element_members};
use crate::support::client::state_class::StateClass;
use crate::support::client::ClientState;
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.ui.UIElement";
const CLASS_NAME: &str = "UIElement";

pub fn build(host: &Rc<Host>) -> ClassDef {
	let class = StateClass::<ClientState>::new(host.client(), CLASS_NAME, LONG_NAME);
	with_item_icon(with_element_members(class), host)
		.constructor(&[ParamType::LuaTable], |c| Ok(new_element(c, CLASS_NAME)))
		.describe(|_, raw| element_text(raw))
		.build()
}
