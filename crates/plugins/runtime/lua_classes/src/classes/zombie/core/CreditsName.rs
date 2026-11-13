//! The Lua class `zombie.core.CreditsName`: one person of the credits screen. An object names its person by the position in the credits book.

use std::rc::Rc;

use pz_lua::{ClassDef, Exception, Return};

use crate::support::client::state_class::{Cx, StateClass};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.core.CreditsName";
pub const CLASS_NAME: &str = "CreditsName";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

fn name(c: &Cx<'_, '_, ClientState>) -> Result<Return, Exception> {
	let book = c.state.credits.borrow();
	Ok(book.name(c.this_raw()? as usize).map_or(Return::Null, |name| Return::Text(name.to_owned())))
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.method("getName", &[], "String", name)
		.build()
}
