//! What the draw methods read from a call: the place of the element it was made on, the texture and font arguments, the colour and the
//! numbers (spec/ui/drawing.md D1 to D4, D8).

use std::rc::Rc;
use std::sync::Arc;

use pz_assets::{LoadedFont, ResolvedTexture};
use pz_lua::{Exception, Value};
use pz_ui::{ElementPlace, Quad, Tint};

use super::ClientState;
use super::colour_objects::{COLOR_CLASS, COLOR_INFO_CLASS, IMMUTABLE_COLOR_CLASS};
use super::element_members::element_of;
use super::state_class::Cx;

type Context<'a, 'b> = Cx<'a, 'b, ClientState>;

/// The numbers of a call reach the engine as 32-bit floats.
pub(crate) fn number(
	c: &Context<'_, '_>,
	index: usize,
) -> f64 {
	f64::from(c.float32(index))
}

/// Where the element the call was made on stands: its absolute position, its own scroll and its own visible flag (D1, D2, D4).
pub(crate) fn place_of(c: &Context<'_, '_>) -> Result<ElementPlace, Exception> {
	let id = element_of(c)?;
	let tree = c.state.tree.borrow();
	let element = tree.get(id).expect("element_of checked the element");
	Ok(ElementPlace {
		x: tree.absolute_x(id),
		y: tree.absolute_y(id),
		scroll_x: element.x_scroll,
		scroll_y: element.y_scroll,
		visible: element.visible,
	})
}

/// The texture given as argument `index`; none for nil.
pub(crate) fn texture_arg(
	c: &Context<'_, '_>,
	index: usize,
) -> Option<Rc<ResolvedTexture>> {
	let raw = c.object_raw(index)?;
	c.state.textures.borrow().texture(raw as usize)
}

/// The font named by argument `index`: the default font for nil (spec/ui/fonts-and-text.md F1). None when the install has no fonts.
pub(crate) fn font_arg(
	c: &Context<'_, '_>,
	index: usize,
) -> Option<Arc<LoadedFont>> {
	let name = c.constant_text(index).unwrap_or_else(|| pz_assets::DEFAULT_FONT.to_string());
	c.state.fonts.borrow().font(&name)
}

/// A tint from four number arguments from `first` on: red, green, blue, alpha.
pub(crate) fn tint_args(
	c: &Context<'_, '_>,
	first: usize,
) -> Tint {
	Tint::new(number(c, first), number(c, first + 1), number(c, first + 2), number(c, first + 3))
}

/// A tint from a colour object given as argument `index`: a `Color`, `ColorInfo` or `ImmutableColor` of the client's colour list with its four
/// channels (spec/ui/textures.md X20, X21), or any other object that has the getters `getR`, `getG`, `getB` and `getA`.
pub(crate) fn colour_object_arg(
	c: &Context<'_, '_>,
	index: usize,
) -> Option<Tint> {
	let object = c.value(index)?;
	let Value::Object(handle) = &object else {
		return None;
	};
	if is_colour_class(&c.lua().class_name_of(handle)) {
		let [red, green, blue, alpha] =
			c.state.colors.borrow().get(handle.bits.raw as usize).copied()?;
		return Some(Tint::new(
			f64::from(red),
			f64::from(green),
			f64::from(blue),
			f64::from(alpha),
		));
	}
	let read = |getter: &str| -> Option<f64> {
		let Value::Function(function) = c.lua().index_get(&object, &Value::text(getter)).ok()?
		else {
			return None;
		};
		function.call(std::slice::from_ref(&object)).ok()?.into_iter().next()?.as_number()
	};
	Some(Tint::new(read("getR")?, read("getG")?, read("getB")?, read("getA")?))
}

fn is_colour_class(class: &str) -> bool {
	matches!(class, COLOR_CLASS | COLOR_INFO_CLASS | IMMUTABLE_COLOR_CLASS)
}

/// Appends a quad the rules made, if they made one.
pub(crate) fn push_quad(
	c: &Context<'_, '_>,
	quad: Option<Quad>,
) {
	if let Some(quad) = quad {
		c.state.frame.borrow_mut().push_quad(quad);
	}
}

/// Appends the quads the rules made.
pub(crate) fn push_quads(
	c: &Context<'_, '_>,
	quads: Vec<Quad>,
) {
	let mut frame = c.state.frame.borrow_mut();
	for quad in quads {
		frame.push_quad(quad);
	}
}
