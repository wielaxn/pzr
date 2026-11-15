//! The Lua class `zombie.network.ServerOptions`.

use std::rc::Rc;

use pz_lua::ClassDef;

use crate::support::host::Host;
use crate::support::option_classes::{Set, option_set};

pub const LONG_NAME: &str = "zombie.network.ServerOptions";

pub fn build(host: &Rc<Host>) -> ClassDef {
	option_set(host, Set::Server)
}
