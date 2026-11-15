//! The Lua class `zombie.SystemDisabler`: engine switches the Lua can read and set, all off until something sets them (spec/ui/core-and-misc-api.md N6).
//!
//! The options screen reads `getUncappedFPS` to hide the frame-rate choices and `getEnableAdvancedSoundOptions` to show the advanced sound page.

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::client::ClientState;
use crate::support::client::state_class::{StateClass, nothing};
use crate::support::host::Host;
use crate::support::params::BOOLEAN;

pub const LONG_NAME: &str = "zombie.SystemDisabler";

pub fn build(host: &Rc<Host>) -> ClassDef {
	StateClass::<ClientState>::new(host.client(), "SystemDisabler", LONG_NAME)
		.static_fn("getUncappedFPS", &[], "boolean", |c| {
			Ok(Return::Bool(c.state.system_disabler.uncapped_fps.get()))
		})
		.static_fn("setUncappedFPS", &[BOOLEAN], "void", |c| {
			c.state.system_disabler.uncapped_fps.set(c.bool(0));
			nothing()
		})
		.static_fn("getEnableAdvancedSoundOptions", &[], "boolean", |c| {
			Ok(Return::Bool(c.state.system_disabler.advanced_sound_options.get()))
		})
		.static_fn("setEnableAdvancedSoundOptions", &[BOOLEAN], "void", |c| {
			c.state.system_disabler.advanced_sound_options.set(c.bool(0));
			nothing()
		})
		.build()
}
