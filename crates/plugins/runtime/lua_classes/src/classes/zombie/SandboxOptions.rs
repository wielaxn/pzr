//! The Lua class `zombie.SandboxOptions`.

use std::rc::Rc;

use pz_lua::ClassDef;

use crate::support::host::Host;
use crate::support::option_classes::{Set, option_set};

pub const LONG_NAME: &str = "zombie.SandboxOptions";

pub fn build(host: &Rc<Host>) -> ClassDef {
	option_set(host, Set::Sandbox)
}
