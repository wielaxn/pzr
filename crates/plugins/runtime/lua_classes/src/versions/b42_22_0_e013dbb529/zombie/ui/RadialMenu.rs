//! The Lua class `zombie.ui.RadialMenu`: the ring of slices the shipped Lua opens for quick commands, an element with extra members
//! (spec/ui/windows-and-widgets.md W16, W17). The slices, the radii and the slice under a point are kept here; the drawing is not (W18).

use std::rc::Rc;

use pz_lua::{ClassDef, Exception, ParamType, Return};
use pz_ui::ElementId;

use crate::support::client::element_members::with_element_members;
use crate::support::client::radial_menu_state::{RadialMenuState, Slice};
use crate::support::client::state_class::{Cx, StateClass, nothing, object};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::{DOUBLE, INT, TEXT};

pub const LONG_NAME: &str = "zombie.ui.RadialMenu";
const CLASS_NAME: &str = "RadialMenu";
/// What no controller is bound to a menu (W16).
const NO_JOYPAD: i32 = -1;

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	// pzr:dev D486 the dial, the round bar and the radial menu keep their values and answer the Lua, and draw nothing: no picture of the needle, the eight triangles or the ring exists yet
	let class = with_element_members(
		StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME).parent("UIElement"),
	)
	.constructor(&[DOUBLE, DOUBLE, DOUBLE, DOUBLE], |c| {
		let id = c.state.tree.borrow_mut().create(CLASS_NAME, None);
		let (inner, outer) = (c.float32(2), c.float32(3));
		if let Some(element) = c.state.tree.borrow_mut().get_mut(id) {
			element.x = c.float32(0);
			element.y = c.float32(1);
			element.width = outer * 2.0;
			element.height = outer * 2.0;
		}
		c.state.radial_menus.borrow_mut().insert(
			id,
			RadialMenuState {
				inner_radius: inner,
				outer_radius: outer,
				joypad: NO_JOYPAD,
				..RadialMenuState::default()
			},
		);
		Ok(object(CLASS_NAME, u64::from(id.0)))
	});
	slice_members(class).build()
}

fn slice_members(class: StateClass<ClientState>) -> StateClass<ClientState> {
	class
		.method("addSlice", &[TEXT, ParamType::Object], "void", |c| {
			let slice = Slice {
				text: c.text(0).map(str::to_owned),
				texture: c.value(1),
			};
			change(c, |menu| menu.slices.push(slice))
		})
		.method("setSliceText", &[INT, TEXT], "void", |c| {
			let (index, text) = (c.int(0), c.text(1).map(str::to_owned));
			change(c, |menu| {
				if let Some(slice) = slice_at(menu, index) {
					slice.text = text;
				}
			})
		})
		.method("setSliceTexture", &[INT, ParamType::Object], "void", |c| {
			let (index, texture) = (c.int(0), c.value(1));
			change(c, |menu| {
				if let Some(slice) = slice_at(menu, index) {
					slice.texture = texture;
				}
			})
		})
		// W16: clearing also resets the open animation and the selection animations; none of them is drawn here
		.method("clear", &[], "void", |c| change(c, |menu| menu.slices.clear()))
		.method("setJoypad", &[INT], "void", |c| {
			let joypad = c.int(0) as i32;
			change(c, |menu| menu.joypad = joypad)
		})
		.method("getSliceIndexFromMouse", &[DOUBLE, DOUBLE], "int", |c| {
			let (x, y) = (c.float32(0), c.float32(1));
			let id = this(c)?;
			let (width, height) = {
				let tree = c.state.tree.borrow();
				tree.get(id).map_or((0.0, 0.0), |element| (element.width, element.height))
			};
			let menus = c.state.radial_menus.borrow();
			Ok(Return::Int(i64::from(
				menus.get(&id).map_or(-1, |menu| menu.slice_at(width, height, x, y)),
			)))
		})
		// pzr:dev D482 a controller never points at a slice: no controller stick state exists yet, so the answer is "none"
		.method("getSliceIndexFromJoypad", &[INT], "int", |_| Ok(Return::Int(-1)))
}

fn slice_at(
	menu: &mut RadialMenuState,
	index: i64,
) -> Option<&mut Slice> {
	usize::try_from(index).ok().and_then(|index| menu.slices.get_mut(index))
}

fn this(c: &Cx<'_, '_, ClientState>) -> Result<ElementId, Exception> {
	Ok(ElementId(c.this_raw()? as u32))
}

fn change(
	c: &Cx<'_, '_, ClientState>,
	change: impl FnOnce(&mut RadialMenuState),
) -> Result<Return, Exception> {
	if let Some(menu) = c.state.radial_menus.borrow_mut().get_mut(&this(c)?) {
		change(menu);
	}
	nothing()
}
