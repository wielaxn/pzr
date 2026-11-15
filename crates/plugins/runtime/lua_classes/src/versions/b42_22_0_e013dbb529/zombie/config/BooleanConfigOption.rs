//! The Lua class `zombie.config.BooleanConfigOption`: the objects of the client options of this kind (spec/ui/options.md O9).

use std::rc::Rc;

use pz_lua::ClassDef;

use crate::support::client::ClientState;
use crate::support::client::config_option_members::{
	BASE_CLASS, BOOLEAN_CLASS, ClientKindShape, with_typed_members,
};
use crate::support::client::state_class::StateClass;
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.config.BooleanConfigOption";

pub fn build(host: &Rc<Host>) -> ClassDef {
	let class =
		StateClass::<ClientState>::new(host.client(), BOOLEAN_CLASS, LONG_NAME).parent(BASE_CLASS);
	with_typed_members(class, &ClientKindShape::Boolean).build()
}
