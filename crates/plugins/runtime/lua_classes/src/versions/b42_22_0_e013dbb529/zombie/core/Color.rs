//! The Lua class `zombie.core.Color`: a colour of red, green, blue and alpha, each a float. spec/ui/textures.md X20, X21.
//!
//! The constructor of four numbers clamps each to 0 to 1; the constructor of three does not and gives alpha 1. The getters give the stored channel as it
//! is. `interp` writes the channel-wise value `this + (to - this) * delta` into a third colour without clamping.

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::client::colour_objects::{
	ALPHA, BLUE, COLOR_CLASS, GREEN, RED, WHITE, channel, colour_text, make_colour, rgba_arg,
	rgba_numbers, this_rgba, write_rgba,
};
use crate::support::client::state_class::{StateClass, object};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::{FLOAT, class};

pub const LONG_NAME: &str = "zombie.core.Color";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

fn clamp_unit(rgba: [f32; 4]) -> [f32; 4] {
	rgba.map(|channel| channel.clamp(0.0, 1.0))
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	let class = StateClass::<ClientState>::new(client, COLOR_CLASS, LONG_NAME)
		.constructor(&[FLOAT, FLOAT, FLOAT], |c| {
			let [red, green, blue, _] = rgba_numbers(c, 0);
			Ok(make_colour(c.state, COLOR_CLASS, [red, green, blue, WHITE[ALPHA]]))
		})
		.constructor(&[FLOAT, FLOAT, FLOAT, FLOAT], |c| {
			Ok(make_colour(c.state, COLOR_CLASS, clamp_unit(rgba_numbers(c, 0))))
		});
	let class = channel(class, "getR", RED);
	let class = channel(class, "getG", GREEN);
	let class = channel(class, "getB", BLUE);
	let class = channel(class, "getRedFloat", RED);
	let class = channel(class, "getGreenFloat", GREEN);
	let class = channel(class, "getBlueFloat", BLUE);
	let class = channel(class, "getAlphaFloat", ALPHA);
	settings(class)
		.method("toString", &[], "String", |c| Ok(Return::Text(colour_text(&this_rgba(c)?))))
		.describe(|state, raw| {
			state.colors.borrow().get(raw as usize).map_or_else(String::new, colour_text)
		})
		.build()
}

/// The members that change a colour.
fn settings(colour: StateClass<ClientState>) -> StateClass<ClientState> {
	colour
		.method("set", &[FLOAT, FLOAT, FLOAT, FLOAT], COLOR_CLASS, |c| {
			let raw = c.this_raw()?;
			write_rgba(c, raw, rgba_numbers(c, 0))?;
			Ok(object(COLOR_CLASS, raw))
		})
		.method("set", &[FLOAT, FLOAT, FLOAT], COLOR_CLASS, |c| {
			let raw = c.this_raw()?;
			let [red, green, blue, _] = rgba_numbers(c, 0);
			let alpha = this_rgba(c)?[ALPHA];
			write_rgba(c, raw, [red, green, blue, alpha])?;
			Ok(object(COLOR_CLASS, raw))
		})
		.method("set", &[class(COLOR_CLASS)], COLOR_CLASS, |c| {
			let raw = c.this_raw()?;
			write_rgba(c, raw, rgba_arg(c, 0)?)?;
			Ok(object(COLOR_CLASS, raw))
		})
		.method("interp", &[class(COLOR_CLASS), FLOAT, class(COLOR_CLASS)], "void", |c| {
			let (from, to) = (this_rgba(c)?, rgba_arg(c, 0)?);
			let delta = c.float32(1);
			let moved = [0, 1, 2, 3].map(|at| from[at] + (to[at] - from[at]) * delta);
			let destination = c
				.object_raw(2)
				.ok_or_else(|| pz_lua::Exception("the destination is not a colour".into()))?;
			write_rgba(c, destination, moved)?;
			Ok(Return::Void)
		})
}
