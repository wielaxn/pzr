//! The Lua class `zombie.characters.CharacterInputBindingSet`: a saved set of the keyboard and controller bindings of the character. No set is
//! saved yet, so the list of loaded sets is empty and resetting changes nothing (spec question `ui.input.bindingset.001`).

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::client::state_class::{StateClass, nothing};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.characters.CharacterInputBindingSet";
const CLASS_NAME: &str = "CharacterInputBindingSet";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

// pzr:dev D202 no binding sets are loaded or saved
/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.static_fn("getLoadedBindingSets", &[], "CharacterInputBindingSet[]", |_| {
			Ok(Return::Array(Vec::new()))
		})
		.static_fn("resetAllToDefault", &[], "void", |_| nothing())
		// no sets are saved (D202), so the saving of all of them succeeds at once
		.static_fn("saveAll", &[], "boolean", |_| Ok(Return::Bool(true)))
		.build()
}
