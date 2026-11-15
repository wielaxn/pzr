//! The Lua class `zombie.ui.MoodlesUI`: the panel that lists a player's moodles at the side of the game screen (spec/ui/widgets-java.md V6). The panel here is an
//! element that takes its place, size and visibility like any element and keeps no moodle: the moodle icons, their wiggle and slide are the HUD step's.

use std::rc::Rc;

use pz_lua::{ClassDef, ParamType};

use crate::support::client::element_members::with_element_members;
use crate::support::client::state_class::{StateClass, nothing, object};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.ui.MoodlesUI";
pub const CLASS_NAME: &str = "MoodlesUI";
/// The panels `UIManager.init` makes: one for each local player slot.
pub const SLOTS: usize = 4;

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The panel of slot `slot` (made with the others the first time any is asked for), as an object; none for a slot outside the four.
pub fn panel_object(
	state: &ClientState,
	slot: i64,
) -> Option<pz_lua::Return> {
	let slot = usize::try_from(slot).ok().filter(|&at| at < SLOTS)?;
	let mut panels = state.moodle_panels.borrow_mut();
	while panels.len() < SLOTS {
		let id = state.tree.borrow_mut().create(CLASS_NAME, None);
		panels.push(id);
	}
	Some(object(CLASS_NAME, u64::from(panels[slot].0)))
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	with_element_members(
		StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME).parent("UIElement"),
	)
	.static_fn("getInstance", &[], "MoodlesUI", |c| {
		Ok(panel_object(c.state, 0).unwrap_or(pz_lua::Return::Null))
	})
	// pzr:dev D622 the moodle panel shows no moodle: a wiggle asked for does nothing and the panel keeps no character
	.static_fn("wiggle", &[ParamType::Object, ParamType::Object], "void", |_| nothing())
	.method("setCharacter", &[ParamType::Object], "void", |_| nothing())
	.build()
}
