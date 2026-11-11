//! The Lua class `zombie.config.ConfigOption`: the base of the objects of the client options; the lists of numbers are objects of this class itself
//! (spec/ui/options.md O9).

use std::rc::Rc;

use pz_lua::ClassDef;

use crate::support::client::ClientState;
use crate::support::client::config_option_members::{BASE_CLASS, with_base_members};
use crate::support::client::state_class::StateClass;
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.config.ConfigOption";

pub fn build(host: &Rc<Host>) -> ClassDef {
	with_base_members(StateClass::<ClientState>::new(host.client(), BASE_CLASS, LONG_NAME)).build()
}
