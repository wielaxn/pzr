//! The Lua class `zombie.core.textures.ColorInfo`: a colour of four numbers (red, green, blue, alpha), made by the Lua and read by the
//! drawing. The objects live in the client state. spec/ui/textures.md X20, X21: `set` and `setRGB` do not clamp.

use std::rc::Rc;

use pz_data::text_number::float_text;
use pz_lua::{ClassDef, Exception, MethodDef, Overload, Return};

use crate::support::client::colour_objects::{
	ALPHA, BLUE, COLOR_CLASS, COLOR_INFO_CLASS, GREEN, RED, WHITE, channel, make_colour,
	rgba_numbers, this_rgba, write_rgba,
};
use crate::support::client::state_class::{StateClass, object};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::FLOAT;

pub const LONG_NAME: &str = "zombie.core.textures.ColorInfo";
pub const CLASS_NAME: &str = COLOR_INFO_CLASS;

/// The class over the client state of the host; `toColor` makes the host's `Color` objects.
pub fn build(host: &Rc<Host>) -> ClassDef {
	let host = host.clone();
	let mut class = build_over(host.client());
	class.methods.push(MethodDef::single(
		"toColor",
		Overload::new(&[], COLOR_CLASS, move |call| {
			let index = call.this.map_or(0, |bits| bits.raw) as usize;
			let rgba = host.client().colors.borrow().get(index).copied();
			let rgba =
				rgba.ok_or_else(|| Exception("the colour is not part of this client".into()))?;
			Ok(make_colour(host.client(), COLOR_CLASS, rgba))
		}),
	));
	class
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	let class = StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.constructor(&[], |c| Ok(make_colour(c.state, CLASS_NAME, WHITE)))
		.constructor(&[FLOAT, FLOAT, FLOAT, FLOAT], |c| {
			Ok(make_colour(c.state, CLASS_NAME, rgba_numbers(c, 0)))
		})
		.method("set", &[FLOAT, FLOAT, FLOAT, FLOAT], CLASS_NAME, |c| {
			write_rgba(c, c.this_raw()?, rgba_numbers(c, 0))?;
			Ok(object(CLASS_NAME, c.this_raw()?))
		})
		.method("setRGB", &[FLOAT, FLOAT, FLOAT], CLASS_NAME, |c| {
			let [red, green, blue, _] = rgba_numbers(c, 0);
			let alpha = this_rgba(c)?[ALPHA];
			write_rgba(c, c.this_raw()?, [red, green, blue, alpha])?;
			Ok(object(CLASS_NAME, c.this_raw()?))
		})
		.method("setRGB", &[FLOAT], CLASS_NAME, |c| {
			let level = c.float32(0);
			let alpha = this_rgba(c)?[ALPHA];
			write_rgba(c, c.this_raw()?, [level, level, level, alpha])?;
			Ok(object(CLASS_NAME, c.this_raw()?))
		});
	let class = channel(class, "getR", RED);
	let class = channel(class, "getG", GREEN);
	let class = channel(class, "getB", BLUE);
	let class = channel(class, "getA", ALPHA);
	// the text the stock prints for a colour: `Color (0.98,0.56,0.11,1.0)` (spec/ui/options.md, probe C_options_misc)
	class
		.method("toString", &[], "String", |c| Ok(Return::Text(colour_text(&this_rgba(c)?))))
		.describe(|state, raw| {
			state.colors.borrow().get(raw as usize).map_or_else(String::new, colour_text)
		})
		.build()
}

fn colour_text(rgba: &[f32; 4]) -> String {
	let text: Vec<String> = rgba.iter().map(|part| float_text(*part)).collect();
	format!("Color ({})", text.join(","))
}
