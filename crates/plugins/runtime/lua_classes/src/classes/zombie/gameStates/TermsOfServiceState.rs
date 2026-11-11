//! The Lua class `zombie.gameStates.TermsOfServiceState`: the screen that shows the terms dialog before the main menu.
//!
//! On entry the engine fires `OnGameStateEnter(<this screen>)`. The Lua builds the dialog and tells the screen what happened through
//! `fromLua0(name)`: `created` says the Lua took the screen over, `exit` lets it leave. A name the screen does not know is an error.
//! spec/ui/boot-and-flow.md B5.

use std::rc::Rc;

use pz_lua::{ClassDef, Exception, Return};

use crate::support::client::state_class::StateClass;
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::TEXT;

pub const LONG_NAME: &str = "zombie.gameStates.TermsOfServiceState";
pub const CLASS_NAME: &str = "TermsOfServiceState";
const CREATED: &str = "created";
const EXIT: &str = "exit";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.method("fromLua0", &[TEXT], "Object", |c| {
			match c.text(0).unwrap_or_default() {
				CREATED => c.state.terms_screen_created.set(true),
				EXIT => c.state.terms_screen_exit_asked.set(true),
				other => {
					return Err(Exception(format!("unhandled TermsOfServiceState action {other}")));
				}
			}
			Ok(Return::Null)
		})
		.build()
}
