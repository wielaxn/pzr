//! The Lua class `zombie.iso.objects.RainManager`: the rain's drops and splashes. Its `isRaining` is the climate manager's; before a world exists
//! it is false (spec weather WP13).

use std::rc::Rc;

use pz_climate::types::float_channel_id::FloatChannelId;
use pz_lua::{ClassDef, Return};

use crate::support::builder::ClassBuilder;
use crate::support::climate_objects::with_climate;
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.iso.objects.RainManager";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "RainManager", LONG_NAME)
		.static_fn("isRaining", &[], "boolean", |c| {
			Ok(Return::Bool(with_climate(c.host, |manager| manager.is_raining()).unwrap_or(false)))
		})
		.static_fn("getRainIntensity", &[], "float", |c| {
			let intensity = with_climate(c.host, |manager| {
				manager.is_raining().then(|| manager.value(FloatChannelId::PrecipitationIntensity))
			});
			Ok(Return::Float(intensity.ok().flatten().unwrap_or(0.0)))
		})
		.build()
}
