//! The Lua class `zombie.ui.UI3DModel`: the element that shows a character model (the creation screens' avatar, the character window's picture).
//! Besides the element members it keeps the settings the Lua gives it; the 3D pass draws the character from them (`support/client/model_draw.rs`,
//! spec/render/animation-api.md AP15, spec/ui/drawing.md D38).

use std::rc::Rc;

use pz_lua::{ClassDef, Exception, ParamType, Return};
use pz_ui::ElementId;

use crate::support::client::element_members::{new_element, with_element_members};
use crate::support::client::enum_members::member;
use crate::support::client::model_preview_state::{ModelPreviewState, PreviewSubject};
use crate::support::client::state_class::{Cx, StateClass, nothing};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::{BOOLEAN, FLOAT, TEXT};

pub const LONG_NAME: &str = "zombie.ui.UI3DModel";
const CLASS_NAME: &str = "UI3DModel";
/// The class table of the compass directions the preview's direction is one of.
const DIRECTIONS_TABLE: &str = "IsoDirections";

/// The animation state a preview's event puts it in: the events of the avatar's action group (`EventIdle`, `EventWalk`, `EventRun`) and the state each leads to.
const EVENT_STATES: [(&str, &str); 3] =
	[("EventIdle", "idle"), ("EventWalk", "walk"), ("EventRun", "run")];

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	let builder = with_element_members(
		StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME).parent("UIElement"),
	)
	.constructor(&[ParamType::LuaTable], |c| Ok(new_element(c, CLASS_NAME)));
	with_view(with_subject(with_animation(builder))).build()
}

/// What the preview shows: the character or the description, and which way it faces.
fn with_subject(builder: StateClass<ClientState>) -> StateClass<ClientState> {
	builder
		.method("setCharacter", &[ParamType::Object], "void", |c| {
			let subject = c.value(0).filter(|value| !value.is_nil()).map(PreviewSubject::Character);
			change_preview(c, |p| p.subject = subject.unwrap_or_default())
		})
		.method("getCharacter", &[], "IsoGameCharacter", |c| {
			Ok(match read_preview(c, |p| p.subject.clone())? {
				PreviewSubject::Character(value) => Return::Value(value),
				PreviewSubject::Description => Return::Null,
			})
		})
		.method("setSurvivorDesc", &[ParamType::Object], "void", |c| {
			change_preview(c, |p| p.subject = PreviewSubject::Description)
		})
		.method("setDirection", &[ParamType::Object], "void", |c| {
			let direction = c.constant_text(0);
			change_preview(c, |p| {
				if let Some(name) = direction {
					p.direction = name;
				}
			})
		})
		.method("getDirection", &[], "IsoDirections", |c| {
			let name = read_preview(c, |p| p.direction.clone())?;
			Ok(member(c.lua(), DIRECTIONS_TABLE, &name))
		})
		.method("setOutfitName", &[TEXT, BOOLEAN, BOOLEAN], "void", |c| {
			change_preview(c, |p| p.outfit_name = c.text(0).unwrap_or_default().to_owned())
		})
		.method("clothingItemChanged", &[TEXT], "void", |_| nothing())
}

/// The animation: the state, the animator's set, its variables and the events that move it.
fn with_animation(builder: StateClass<ClientState>) -> StateClass<ClientState> {
	builder
		.method("setState", &[TEXT], "void", |c| {
			change_preview(c, |p| p.animation_state = c.text(0).unwrap_or_default().to_owned())
		})
		// measured on the stock (run `createnames`): `getState` answers nil on the creation screen's avatar before and after the Lua set its state and chose animations
		.method("getState", &[], "String", |_| Ok(Return::Null))
		.method("setAnimSetName", &[TEXT], "void", |c| {
			change_preview(c, |p| p.anim_set_name = c.text(0).unwrap_or_default().to_owned())
		})
		.method("setVariable", &[TEXT, ParamType::Object], "void", |c| {
			let name = c.text(0).unwrap_or_default().to_owned();
			let value = c.constant_text(1).unwrap_or_default();
			change_preview(c, |p| {
				p.variables.insert(name, value);
			})
		})
		.method("getVariable", &[TEXT], "String", |c| {
			let name = c.text(0).unwrap_or_default().to_owned();
			Ok(read_preview(c, |p| p.variables.get(&name).cloned())?
				.map_or(Return::Null, Return::Text))
		})
		.method("clearVariable", &[TEXT], "void", |c| {
			let name = c.text(0).unwrap_or_default().to_owned();
			change_preview(c, |p| {
				p.variables.remove(&name);
			})
		})
		.method("clearVariables", &[], "void", |c| change_preview(c, |p| p.variables.clear()))
		.method("reportEvent", &[TEXT], "void", |c| {
			let event = c.text(0).unwrap_or_default().to_owned();
			let state =
				EVENT_STATES.iter().find(|(name, _)| *name == event).map(|(_, state)| *state);
			change_preview(c, |p| {
				if let Some(state) = state {
					p.animation_state = state.to_owned();
				}
			})
		})
		.method("setDoRandomExtAnimations", &[BOOLEAN], "void", |c| {
			change_preview(c, |p| p.do_random_ext_animations = c.bool(0))
		})
		.method("setAnimate", &[BOOLEAN], "void", |c| change_preview(c, |p| p.animate = c.bool(0)))
}

/// The view: how the character is framed in the rectangle.
fn with_view(builder: StateClass<ClientState>) -> StateClass<ClientState> {
	builder
		.method("setIsometric", &[BOOLEAN], "void", |c| {
			change_preview(c, |p| p.isometric = c.bool(0))
		})
		.method("setXOffset", &[FLOAT], "void", |c| {
			change_preview(c, |p| p.x_offset = c.float32(0))
		})
		.method("setYOffset", &[FLOAT], "void", |c| {
			change_preview(c, |p| {
				p.y_offset = c.float32(0);
				p.has_y_offset = true;
			})
		})
		.method("setZoom", &[FLOAT], "void", |c| change_preview(c, |p| p.zoom = c.float32(0)))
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

/// Reads the settings of the preview the method was called on.
fn read_preview<R>(
	c: &Cx<'_, '_, ClientState>,
	read: impl FnOnce(&ModelPreviewState) -> R,
) -> Result<R, Exception> {
	let id = ElementId(c.this_raw()? as u32);
	let mut previews = c.state.model_previews.borrow_mut();
	Ok(read(previews.entry(id).or_default()))
}
