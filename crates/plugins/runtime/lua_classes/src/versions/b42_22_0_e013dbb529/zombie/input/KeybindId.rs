//! The Lua class `zombie.input.KeybindId`: the name of an action the keys can be bound to (`KeybindId.MELEE`). Each constant prints as, and
//! `getId` answers, the name the bindings file uses for the action (spec/ui/input.md I28).

use std::rc::Rc;

use pz_lua::{ClassDef, Exception, Return};

use crate::support::client::class_constants::text_of_object;
use crate::support::client::state_class::StateClass;
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.input.KeybindId";
const CLASS_NAME: &str = "KeybindId";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.method("getId", &[], "String", |c| {
			let bits = c.call().this.ok_or_else(|| Exception("no object".into()))?;
			Ok(text_of_object(c.lua(), bits, CLASS_NAME).map_or(Return::Null, Return::Text))
		})
		.build()
}
