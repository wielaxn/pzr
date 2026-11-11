//! The Lua class `zombie.core.ImmutableColor`: a colour that is only read (the hair colours of the descriptions). The objects are colour
//! objects of the client state; `getRedFloat`, `getGreenFloat` and `getBlueFloat` give its channels (spec/ui/textures.md X21).

use std::rc::Rc;

use pz_lua::ClassDef;

use crate::support::client::colour_objects::{BLUE, GREEN, IMMUTABLE_COLOR_CLASS, RED, channel};
use crate::support::client::state_class::StateClass;
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.core.ImmutableColor";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	let class = StateClass::<ClientState>::new(client, IMMUTABLE_COLOR_CLASS, LONG_NAME);
	let class = channel(class, "getRedFloat", RED);
	let class = channel(class, "getGreenFloat", GREEN);
	channel(class, "getBlueFloat", BLUE).build()
}
