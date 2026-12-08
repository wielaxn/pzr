//! The Lua class `zombie.iso.SearchMode`: the search mode's switch for each local player (spec/ui/call-census.md: the shipped search manager calls
//! `getSearchMode():setEnabled(playerNum, flag)` when it makes and when it destroys a player's search window).

use std::rc::Rc;

use pz_lua::ClassDef;

use crate::support::client::state_class::{StateClass, nothing};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::{BOOLEAN, INT};

pub const LONG_NAME: &str = "zombie.iso.SearchMode";
pub const CLASS_NAME: &str = "SearchMode";
/// How many local players the switch has a place for.
pub const PLAYER_SLOTS: usize = 4;

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		// pzr:dev D1715 the search mode keeps a player's switch and draws nothing: the blur, darkness and radius of the search view are not made, and its `getSearchModeForPlayer` is not answered
		.method("setEnabled", &[INT, BOOLEAN], "void", |c| {
			let player = usize::try_from(c.int(0)).ok().filter(|&at| at < PLAYER_SLOTS);
			if let Some(player) = player {
				let mut enabled = c.state.search_mode_enabled.get();
				enabled[player] = c.bool(1);
				c.state.search_mode_enabled.set(enabled);
			}
			nothing()
		})
		.build()
}
