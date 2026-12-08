//! The Lua class `zombie.ui.MoodlesUI`: the panel that lists a player's moodles at the side of the game screen (spec/ui/widgets-java.md V6,
//! spec/ui/body-and-moodles.md BM1 to BM8). The panel is an element that takes its place, size and visibility like any element; its slots follow the levels the
//! frame shares and it draws them itself (`support/client/moodle_panel_*`).

use std::rc::Rc;

use pz_lua::{ClassDef, ParamType};

use crate::support::client::element_members::with_element_members;
use crate::support::client::moodle_kind::MoodleKind;
use crate::support::client::moodle_panel_place::ensure_panels;
use crate::support::client::state_class::{Cx, StateClass, nothing, object};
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
	let panels = ensure_panels(state);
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
	// pzr:dev D622 a wiggle asked for by character names no player: it wiggles the one local player's panel whoever the character is
	.static_fn("wiggle", &[ParamType::Object, ParamType::Object], "void", |c| {
		wiggle_first_panel(c, 1);
		nothing()
	})
	.method("wiggle", &[ParamType::Object], "void", |c| {
		wiggle_first_panel(c, 0);
		nothing()
	})
	.method("setCharacter", &[ParamType::Object], "void", |_| nothing())
	.build()
}

/// Starts the wiggle of the moodle named by argument `index` on the local player's panel, when that moodle has a slot.
fn wiggle_first_panel(
	c: &Cx<'_, '_, ClientState>,
	index: usize,
) {
	let Some(kind) = c.constant_text(index).and_then(|name| MoodleKind::from_enum_name(&name))
	else {
		return;
	};
	let Some(panel) = c.state.moodle_panels.borrow().first().copied() else {
		return;
	};
	if let Some(state) = c.state.moodle_panel_states.borrow_mut().get_mut(&panel) {
		state.slots[kind.index()].start_wiggle();
	}
}
