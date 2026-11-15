//! The Lua class `zombie.worldMap.UIWorldMap`: the element that shows the world map. Only its element members exist so far; the map data
//! and its drawing belong to the map steps (spec/ui/map-view.md).

use std::rc::Rc;

use pz_lua::{ClassDef, ParamType};

use crate::support::client::element_members::{new_element, with_element_members};
use crate::support::client::state_class::{StateClass, object};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.worldMap.UIWorldMap";
const CLASS_NAME: &str = "UIWorldMap";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	with_element_members(
		StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME).parent("UIElement"),
	)
	.constructor(&[ParamType::LuaTable], |c| Ok(new_element(c, CLASS_NAME)))
	// pzr:dev D160 the map view's interface objects (versions 1 to 3) are empty shells whose members answer as not yet built; the stock objects hold the map
	.method("getAPIv1", &[], "UIWorldMapV1", |c| Ok(object("UIWorldMapV1", c.this_raw()?)))
	.method("getAPIv2", &[], "UIWorldMapV2", |c| Ok(object("UIWorldMapV2", c.this_raw()?)))
	.method("getAPIv3", &[], "UIWorldMapV3", |c| Ok(object("UIWorldMapV3", c.this_raw()?)))
	.build()
}
