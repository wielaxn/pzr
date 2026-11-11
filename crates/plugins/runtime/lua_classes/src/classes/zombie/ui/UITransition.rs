//! The Lua class `zombie.ui.UITransition`: the hover fade clock of a widget (spec/ui/windows-and-widgets.md W14). The Lua sets the direction
//! with `setFadeIn`, calls `update` once per draw and reads `fraction` as a blend factor. The clock the update reads (`now` and the time since
//! the manager's last render) is the client state's; the frame step sets it.

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::client::state_class::{StateClass, nothing};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::{BOOLEAN, FLOAT};

pub const LONG_NAME: &str = "zombie.ui.UITransition";
const CLASS_NAME: &str = "UITransition";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.constructor(&[], |c| Ok(c.state.transitions.make(CLASS_NAME, Default::default())))
		.method("setFadeIn", &[BOOLEAN], "void", |c| {
			let fade_in = c.bool(0);
			c.state.transitions.with(c.call(), |t| t.set_fade_in(fade_in))?;
			nothing()
		})
		.method("update", &[], "void", |c| {
			let (now_ms, frame_ms) = c.state.ui_clock.get();
			c.state.transitions.with(c.call(), |t| t.update(now_ms, frame_ms))?;
			nothing()
		})
		.method("fraction", &[], "float", |c| {
			Ok(Return::Float(c.state.transitions.with(c.call(), |t| t.fraction())? as f32))
		})
		.method("init", &[FLOAT, BOOLEAN], "void", |c| {
			let (duration, fade_out) = (c.float(0), c.bool(1));
			c.state.transitions.with(c.call(), |t| t.init(duration, fade_out))?;
			nothing()
		})
		.method("reset", &[], "void", |c| {
			c.state.transitions.with(c.call(), |t| t.reset())?;
			nothing()
		})
		.method("setIgnoreUpdateTime", &[BOOLEAN], "void", |c| {
			let ignore = c.bool(0);
			c.state.transitions.with(c.call(), |t| t.ignore_update_time = ignore)?;
			nothing()
		})
		.method("getElapsed", &[], "float", |c| {
			Ok(Return::Float(c.state.transitions.with(c.call(), |t| t.elapsed_ms)? as f32))
		})
		.method("setElapsed", &[FLOAT], "void", |c| {
			let elapsed = c.float(0);
			c.state.transitions.with(c.call(), |t| t.elapsed_ms = elapsed)?;
			nothing()
		})
		.build()
}
