//! The Lua class `zombie.core.skinnedmodel.visual.HumanVisual`: how a human character looks (skin, hair, beard, body hair, the extra body pictures). So far the
//! one shared look of the description the creation screens fill (deviation D123); the screens' hair, beard, colour and skin choices are kept in it, and
//! the played character is drawn from it.

use std::rc::Rc;

use pz_lua::{ClassDef, ParamType, Return};

use crate::support::client::colour_objects::{IMMUTABLE_COLOR_CLASS, make_colour, rgba_arg};
use crate::support::client::human_look::HumanLook;
use crate::support::client::random_look::randomise_look;
use crate::support::client::state_class::{Cx, StateClass, nothing};
use crate::support::client::ClientState;
use crate::support::host::Host;
use crate::support::params::{INT, TEXT};

pub const LONG_NAME: &str = "zombie.core.skinnedmodel.visual.HumanVisual";
pub const CLASS_NAME: &str = "HumanVisual";
/// A colour of the look is opaque.
const OPAQUE: f32 = 1.0;

pub fn build(host: &Rc<Host>) -> ClassDef {
	let class = StateClass::<ClientState>::new(host.client(), CLASS_NAME, LONG_NAME);
	let class = with_styles(class);
	let class = with_colours(class);
	with_clear(with_body(class), host.handle()).build()
}

fn look<R>(
	c: &Cx<'_, '_, ClientState>,
	read: impl FnOnce(&HumanLook) -> R,
) -> R {
	read(&c.state.human_look.borrow())
}

fn change(
	c: &Cx<'_, '_, ClientState>,
	apply: impl FnOnce(&mut HumanLook),
) -> Result<Return, pz_lua::Exception> {
	apply(&mut c.state.human_look.borrow_mut());
	nothing()
}

/// The colour of the look chosen by `pick`, as an object.
fn colour(
	c: &Cx<'_, '_, ClientState>,
	pick: fn(&HumanLook) -> [f32; 3],
) -> Return {
	let [red, green, blue] = look(c, pick);
	make_colour(c.state, IMMUTABLE_COLOR_CLASS, [red, green, blue, OPAQUE])
}


fn with_styles(class: StateClass<ClientState>) -> StateClass<ClientState> {
	class
		.method("getHairModel", &[], "String", |c| {
			Ok(Return::Text(look(c, |l| l.hair_model.clone())))
		})
		.method("setHairModel", &[TEXT], "void", |c| {
			let model = c.text(0).unwrap_or_default().to_owned();
			change(c, |l| l.hair_model = model)
		})
		// a woman has no beard to show whatever the look holds (measured on the stock: nil for women, the style's name for men, empty for no style)
		.method("getBeardModel", &[], "String", |c| {
			if c.state.survivor.borrow().female {
				return Ok(Return::Null);
			}
			Ok(Return::Text(look(c, |l| l.beard_model.clone())))
		})
		.method("setBeardModel", &[TEXT], "void", |c| {
			let model = c.text(0).unwrap_or_default().to_owned();
			change(c, |l| l.beard_model = model)
		})
}

fn with_colours(class: StateClass<ClientState>) -> StateClass<ClientState> {
	class
		.method("getHairColor", &[], IMMUTABLE_COLOR_CLASS, |c| Ok(colour(c, |l| l.hair_colour)))
		.method("getBeardColor", &[], IMMUTABLE_COLOR_CLASS, |c| Ok(colour(c, |l| l.beard_colour)))
		.method("getNaturalHairColor", &[], IMMUTABLE_COLOR_CLASS, |c| {
			Ok(colour(c, |l| l.natural_hair_colour))
		})
		.method("getNaturalBeardColor", &[], IMMUTABLE_COLOR_CLASS, |c| {
			Ok(colour(c, |l| l.natural_beard_colour))
		})
		.method("setHairColor", &[ParamType::Object], "void", |c| {
			let [red, green, blue, _] = rgba_arg(c, 0)?;
			change(c, |l| l.hair_colour = [red, green, blue])
		})
		.method("setBeardColor", &[ParamType::Object], "void", |c| {
			let [red, green, blue, _] = rgba_arg(c, 0)?;
			change(c, |l| l.beard_colour = [red, green, blue])
		})
		.method("setNaturalHairColor", &[ParamType::Object], "void", |c| {
			let [red, green, blue, _] = rgba_arg(c, 0)?;
			change(c, |l| l.natural_hair_colour = [red, green, blue])
		})
		.method("setNaturalBeardColor", &[ParamType::Object], "void", |c| {
			let [red, green, blue, _] = rgba_arg(c, 0)?;
			change(c, |l| l.natural_beard_colour = [red, green, blue])
		})
}

fn with_body(class: StateClass<ClientState>) -> StateClass<ClientState> {
	class
		.method("getSkinTextureIndex", &[], "int", |c| {
			Ok(Return::Int(i64::from(look(c, |l| l.skin_index))))
		})
		.method("setSkinTextureIndex", &[INT], "void", |c| {
			let index = c.int(0) as i32;
			change(c, |l| l.skin_index = index)
		})
		.method("getBodyHairIndex", &[], "int", |c| {
			Ok(Return::Int(i64::from(look(c, |l| l.body_hair_index))))
		})
		.method("setBodyHairIndex", &[INT], "void", |c| {
			let index = c.int(0) as i32;
			change(c, |l| l.body_hair_index = index)
		})
		.method("hasBodyVisualFromItemType", &[TEXT], "boolean", |c| {
			let item_type = c.text(0).unwrap_or_default().to_owned();
			Ok(Return::Bool(look(c, |l| l.has_body_visual(&item_type))))
		})
		.method("addBodyVisualFromItemType", &[TEXT], "void", |c| {
			let item_type = c.text(0).unwrap_or_default().to_owned();
			change(c, |l| l.add_body_visual(&item_type))
		})
		.method("removeBodyVisualFromItemType", &[TEXT], "void", |c| {
			let item_type = c.text(0).unwrap_or_default().to_owned();
			change(c, |l| l.remove_body_visual(&item_type))
		})
}

/// `clear` takes every picture off the look and draws a new hair style, beard style and hair colour (a client with no install keeps the plain look).
fn with_clear(
	class: StateClass<ClientState>,
	host: std::rc::Weak<Host>,
) -> StateClass<ClientState> {
	class.method("clear", &[], "void", move |c| {
		change(c, |l| *l = HumanLook::default())?;
		if let Some(host) = host.upgrade() {
			randomise_look(&host);
		}
		nothing()
	})
}
