//! The Lua class `zombie.ui.UIElement`: the engine side of every widget the shipped interface Lua builds.
//!
//! `UIElement.new(table)` makes an element linked to the Lua table; the members are the shared element members (spec/ui/element-tree.md).

use std::rc::Rc;

use pz_lua::{ClassDef, ParamType};

use crate::support::client::element_members::{new_element, with_element_members};
use crate::support::client::state_class::StateClass;
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.ui.UIElement";
const CLASS_NAME: &str = "UIElement";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	with_element_members(StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME))
		.constructor(&[ParamType::LuaTable], |c| Ok(new_element(c, CLASS_NAME)))
		.build()
}
