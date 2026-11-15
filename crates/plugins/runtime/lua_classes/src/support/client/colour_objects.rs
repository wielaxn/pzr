//! The colour objects of the client: `Color`, `ColorInfo` and `ImmutableColor` objects all stand for one entry of the client's colour list (red,
//! green, blue, alpha), so a colour made by one class can be given to a member of another (spec/ui/textures.md X20, X21).

use pz_lua::{Exception, Lua, Return, Value};

use super::ClientState;
use super::state_class::{Cx, StateClass, object};

pub const COLOR_CLASS: &str = "Color";
pub const COLOR_INFO_CLASS: &str = "ColorInfo";
pub const IMMUTABLE_COLOR_CLASS: &str = "ImmutableColor";

/// What a colour of no numbers is.
pub const WHITE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
/// The channel positions of a colour.
pub const RED: usize = 0;
pub const GREEN: usize = 1;
pub const BLUE: usize = 2;
pub const ALPHA: usize = 3;

const NOT_OF_THIS_CLIENT: &str = "the colour is not part of this client";

/// The text the stock prints for a colour of any of the classes: `Color (0.98,0.56,0.11,1.0)` (spec/ui/options.md, probe C_options_misc;
/// tests/oracle/items/s1_item_look.lua for a `Color`).
pub fn colour_text(rgba: &[f32; 4]) -> String {
	let text: Vec<String> =
		rgba.iter().map(|part| pz_data::text_number::float_text(*part)).collect();
	format!("Color ({})", text.join(","))
}

/// Makes a colour object of a class.
pub fn make_colour(
	state: &ClientState,
	class: &str,
	rgba: [f32; 4],
) -> Return {
	object(class, store(state, rgba))
}

/// Makes a colour object of a class as a Lua value, for the lists of colours.
pub fn colour_value(
	state: &ClientState,
	lua: &Lua,
	class: &str,
	rgba: [f32; 4],
) -> Result<Value, Exception> {
	let Return::Object {
		bits,
		..
	} = make_colour(state, class, rgba)
	else {
		return Ok(Value::Nil);
	};
	lua.make_object(bits, class).map_err(|why| Exception(why.to_string()))
}

fn store(
	state: &ClientState,
	rgba: [f32; 4],
) -> u64 {
	let mut colors = state.colors.borrow_mut();
	colors.push(rgba);
	(colors.len() - 1) as u64
}

/// The colour the call was made on.
pub fn this_rgba(c: &Cx<'_, '_, ClientState>) -> Result<[f32; 4], Exception> {
	rgba_at(c, c.this_raw()?)
}

/// The colour given as argument `index`.
pub fn rgba_arg(
	c: &Cx<'_, '_, ClientState>,
	index: usize,
) -> Result<[f32; 4], Exception> {
	let raw =
		c.object_raw(index).ok_or_else(|| Exception("the argument is not a colour".into()))?;
	rgba_at(c, raw)
}

fn rgba_at(
	c: &Cx<'_, '_, ClientState>,
	raw: u64,
) -> Result<[f32; 4], Exception> {
	c.state
		.colors
		.borrow()
		.get(raw as usize)
		.copied()
		.ok_or_else(|| Exception(NOT_OF_THIS_CLIENT.to_string()))
}

/// Gives the colour at `raw` the numbers `rgba`.
pub fn write_rgba(
	c: &Cx<'_, '_, ClientState>,
	raw: u64,
	rgba: [f32; 4],
) -> Result<(), Exception> {
	let mut colors = c.state.colors.borrow_mut();
	let slot =
		colors.get_mut(raw as usize).ok_or_else(|| Exception(NOT_OF_THIS_CLIENT.to_string()))?;
	*slot = rgba;
	Ok(())
}

/// The four numbers of argument positions `first` to `first + 3`.
pub fn rgba_numbers(
	c: &Cx<'_, '_, ClientState>,
	first: usize,
) -> [f32; 4] {
	[c.float32(first), c.float32(first + 1), c.float32(first + 2), c.float32(first + 3)]
}

/// A float getter of one channel.
pub fn channel(
	class: StateClass<ClientState>,
	name: &str,
	index: usize,
) -> StateClass<ClientState> {
	class.method(name, &[], "float", move |c| Ok(Return::Float(this_rgba(c)?[index])))
}
