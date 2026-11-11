//! The Lua class `zombie.ui.UI3DModel`: the element that shows a model (the character preview). Besides the element members it keeps the
//! settings the Lua gives it; the model and its drawing belong to the drawing step.

use std::rc::Rc;

use pz_lua::{ClassDef, Exception, ParamType, Return};
use pz_ui::ElementId;

use crate::support::client::element_members::{new_element, with_element_members};
use crate::support::client::model_preview_state::ModelPreviewState;
use crate::support::client::state_class::{Cx, StateClass, nothing};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::{BOOLEAN, FLOAT, TEXT};

pub const LONG_NAME: &str = "zombie.ui.UI3DModel";
const CLASS_NAME: &str = "UI3DModel";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	with_element_members(
		StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME).parent("UIElement"),
	)
	.constructor(&[ParamType::LuaTable], |c| Ok(new_element(c, CLASS_NAME)))
	.method("setDirection", &[ParamType::Object], "void", |c| {
		let direction = c.constant_text(0);
		change_preview(c, |p| p.direction = direction)
	})
	.method("setDoRandomExtAnimations", &[BOOLEAN], "void", |c| {
		change_preview(c, |p| p.do_random_ext_animations = c.bool(0))
	})
	.method("setIsometric", &[BOOLEAN], "void", |c| change_preview(c, |p| p.isometric = c.bool(0)))
	.method("setState", &[TEXT], "void", |c| {
		change_preview(c, |p| p.animation_state = c.text(0).unwrap_or_default().to_owned())
	})
	.method("setSurvivorDesc", &[ParamType::Object], "void", |c| {
		change_preview(c, |p| p.has_survivor = c.value(0).is_some())
	})
	.method("setYOffset", &[FLOAT], "void", |c| change_preview(c, |p| p.y_offset = c.float32(0)))
	.method("setZoom", &[FLOAT], "void", |c| change_preview(c, |p| p.zoom = c.float32(0)))
	.build()
}

/// Changes the settings of the preview the method was called on.
fn change_preview(
	c: &Cx<'_, '_, ClientState>,
	change: impl FnOnce(&mut ModelPreviewState),
) -> Result<Return, Exception> {
	let id = ElementId(c.this_raw()? as u32);
	change(c.state.model_previews.borrow_mut().entry(id).or_default());
	nothing()
}
