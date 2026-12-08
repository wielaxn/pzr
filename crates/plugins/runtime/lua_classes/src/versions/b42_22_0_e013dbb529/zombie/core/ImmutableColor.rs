//! The Lua class `zombie.core.ImmutableColor`: a colour that is only read (the hair colours of the descriptions). The objects are colour
//! objects of the client state; `getRedFloat`, `getGreenFloat` and `getBlueFloat` give its channels (spec/ui/textures.md X21).

use std::rc::Rc;

use pz_lua::ClassDef;

use crate::support::client::colour_objects::{
	ALPHA, BLUE, GREEN, IMMUTABLE_COLOR_CLASS, RED, WHITE, channel, make_colour, rgba_numbers,
};
use crate::support::client::state_class::StateClass;
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::FLOAT;

pub const LONG_NAME: &str = "zombie.core.ImmutableColor";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	// pzr:dev D1561 the channels of an ImmutableColor made by `new` are kept as given, with no clamp to 0..1; the stock's clamping (if any) is not measured
	let class = StateClass::<ClientState>::new(client, IMMUTABLE_COLOR_CLASS, LONG_NAME)
		.constructor(&[FLOAT, FLOAT, FLOAT], |c| {
			let [red, green, blue, _] = rgba_numbers(c, 0);
			Ok(make_colour(c.state, IMMUTABLE_COLOR_CLASS, [red, green, blue, WHITE[ALPHA]]))
		})
		.constructor(&[FLOAT, FLOAT, FLOAT, FLOAT], |c| {
			Ok(make_colour(c.state, IMMUTABLE_COLOR_CLASS, rgba_numbers(c, 0)))
		});
	let class = channel(class, "getRedFloat", RED);
	let class = channel(class, "getGreenFloat", GREEN);
	channel(class, "getBlueFloat", BLUE).build()
}
