//! The Lua class `zombie.network.ServerOptions$TextServerOption`: a server option of several lines of text.

use std::rc::Rc;

use pz_lua::ClassDef;

use crate::support::host::Host;
use crate::support::option_classes::{Set, option_class};
use crate::support::options::OptionKind;

pub const LONG_NAME: &str = "zombie.network.ServerOptions$TextServerOption";

pub fn build(host: &Rc<Host>) -> ClassDef {
	option_class(host, Set::Server, OptionKind::Paragraph)
}
