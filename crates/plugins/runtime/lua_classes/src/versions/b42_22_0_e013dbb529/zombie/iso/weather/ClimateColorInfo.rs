//! The Lua class `zombie.iso.weather.ClimateColorInfo`: a colour of the climate, how it looks outside and inside. The shipped scripts set the
//! manager's fixed colours and the weather period's cloud colours with `setExterior` and `setInterior` when the manager is made.

use std::rc::Rc;

use pz_climate::types::color_slot::ColorSlot;
use pz_climate::types::rgba::Rgba;
use pz_lua::{ClassDef, Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::client::colour_objects::{COLOR_CLASS, make_colour};
use crate::support::climate_objects::{ClimateObject, change_climate, this_object, with_climate};
use crate::support::host::{Host, fail};
use crate::support::params::{FLOAT, nothing};

pub const LONG_NAME: &str = "zombie.iso.weather.ClimateColorInfo";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "ClimateColorInfo", LONG_NAME)
		.method("setExterior", &[FLOAT, FLOAT, FLOAT, FLOAT], "void", |c| {
			set_colour(c, |info, colour| info.exterior = colour)
		})
		.method("setInterior", &[FLOAT, FLOAT, FLOAT, FLOAT], "void", |c| {
			set_colour(c, |info, colour| info.interior = colour)
		})
		.method("getExterior", &[], "Color", |c| side(c, |info| info.exterior))
		.method("getInterior", &[], "Color", |c| side(c, |info| info.interior))
		.build()
}

/// The colour of one side as a `Color` object: the fixed colour of the slot, or the final value of a colour channel.
fn side(
	c: &Ctx<'_, '_>,
	pick: impl FnOnce(pz_climate::types::color_info::ColorInfo) -> Rgba,
) -> Result<Return, Exception> {
	let info = match this_object(c)? {
		ClimateObject::ColorInfo(slot) => with_climate(c.host, |manager| manager.color(slot))?,
		ClimateObject::ChannelColour(0) => {
			with_climate(c.host, |manager| manager.global_light().final_value())?
		}
		ClimateObject::ChannelColour(_) => {
			with_climate(c.host, |manager| manager.new_fog().final_value())?
		}
		_ => return Err(fail("the object is not a climate colour")),
	};
	let colour = pick(info);
	Ok(make_colour(
		c.host.client(),
		COLOR_CLASS,
		[colour.red, colour.green, colour.blue, colour.alpha],
	))
}

fn slot_of(c: &Ctx<'_, '_>) -> Result<ColorSlot, Exception> {
	match this_object(c)? {
		ClimateObject::ColorInfo(slot) => Ok(slot),
		_ => Err(fail("the object is not a climate colour")),
	}
}

fn set_colour(
	c: &Ctx<'_, '_>,
	set: impl FnOnce(&mut pz_climate::types::color_info::ColorInfo, Rgba),
) -> Result<pz_lua::Return, Exception> {
	let slot = slot_of(c)?;
	let colour = Rgba::new(c.float32(0), c.float32(1), c.float32(2), c.float32(3));
	change_climate(c.host, |manager| set(manager.color_mut(slot), colour))?;
	nothing()
}
