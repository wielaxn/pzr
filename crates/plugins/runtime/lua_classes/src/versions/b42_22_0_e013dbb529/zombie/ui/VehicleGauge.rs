//! The Lua class `zombie.ui.VehicleGauge`: a dial with a needle, an element the vehicle dashboard builds (spec/ui/widgets-java.md V8). The value, the
//! picture and the needle's numbers are kept here; the drawing of the picture and the needle is not.

use std::rc::Rc;

use pz_lua::{ClassDef, Exception, ParamType, Return};
use pz_ui::ElementId;

use crate::support::client::element_members::with_element_members;
use crate::support::client::meter_state::{DEFAULT_NEEDLE_WIDTH, GaugeState};
use crate::support::client::state_class::{Cx, StateClass, nothing, object};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::DOUBLE;

pub const LONG_NAME: &str = "zombie.ui.VehicleGauge";
const CLASS_NAME: &str = "VehicleGauge";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	// pzr:dev D486 the dial, the round bar and the radial menu keep their values and answer the Lua, and draw nothing: no picture of the needle, the eight triangles or the ring exists yet
	let params = [ParamType::Object, DOUBLE, DOUBLE, DOUBLE, DOUBLE];
	let class = with_element_members(
		StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME).parent("UIElement"),
	)
	.constructor(&params, |c| {
		let id = c.state.tree.borrow_mut().create(CLASS_NAME, None);
		let texture = c.value(0);
		resize_to(c, id, c.object_raw(0));
		c.state.gauges.borrow_mut().insert(
			id,
			GaugeState {
				texture,
				needle_x: c.float32(1),
				needle_y: c.float32(2),
				min_angle: c.float32(3),
				max_angle: c.float32(4),
				needle_width: DEFAULT_NEEDLE_WIDTH,
				value: 0.0,
			},
		);
		Ok(object(CLASS_NAME, u64::from(id.0)))
	});
	members(class).build()
}

fn members(class: StateClass<ClientState>) -> StateClass<ClientState> {
	class
		.method("setValue", &[DOUBLE], "void", |c| {
			let value = c.float32(0);
			change(c, |gauge| gauge.set_value(value))
		})
		.method("setNeedleWidth", &[DOUBLE], "void", |c| {
			let width = c.float32(0);
			change(c, |gauge| gauge.needle_width = width)
		})
		.method("setTexture", &[ParamType::Object], "void", |c| {
			let (id, texture) = (this(c)?, c.value(0));
			resize_to(c, id, c.object_raw(0));
			change(c, |gauge| gauge.texture = texture)
		})
}

/// V8: the gauge is as large as its picture.
fn resize_to(
	c: &Cx<'_, '_, ClientState>,
	id: ElementId,
	texture: Option<u64>,
) {
	let size = texture.and_then(|raw| c.state.textures.borrow().size(raw as usize));
	if let (Some(size), Some(element)) = (size, c.state.tree.borrow_mut().get_mut(id)) {
		element.width = size.width as f32;
		element.height = size.height as f32;
	}
}

fn this(c: &Cx<'_, '_, ClientState>) -> Result<ElementId, Exception> {
	Ok(ElementId(c.this_raw()? as u32))
}

fn change(
	c: &Cx<'_, '_, ClientState>,
	change: impl FnOnce(&mut GaugeState),
) -> Result<Return, Exception> {
	if let Some(gauge) = c.state.gauges.borrow_mut().get_mut(&this(c)?) {
		change(gauge);
	}
	nothing()
}
