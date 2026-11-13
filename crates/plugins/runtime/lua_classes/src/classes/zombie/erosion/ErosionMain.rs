//! The Lua class `zombie.erosion.ErosionMain`: the erosion system's one object. The first slice answers the configuration it reads at the start
//! and the season object (spec/sim/live-start.md LS34).

use std::rc::Rc;

use pz_lua::{ClassDef, MethodDef, Overload};

use crate::classes::zombie::erosion::erosion_config::CLASS_NAME as CONFIG_CLASS;
use crate::support::client::state_class::{StateClass, object};
use crate::support::client::{ClientState, SharedClient};
use crate::support::climate_objects::{ClimateObject, climate_object};
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.erosion.ErosionMain";
const CLASS_NAME: &str = "ErosionMain";

/// The class over the host: `getSeasons()` is the season object of the clock's date.
pub fn build(host: &Rc<Host>) -> ClassDef {
	let mut class = build_over(host.client());
	let host = host.clone();
	class.methods.push(MethodDef::single(
		"getSeasons",
		Overload::new(&[], "ErosionSeason", move |_| {
			climate_object(&host, ClimateObject::Season(0))
		}),
	));
	class
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.static_fn("getInstance", &[], CLASS_NAME, |_| Ok(object(CLASS_NAME, 0)))
		.method("getConfig", &[], CONFIG_CLASS, |_| Ok(object(CONFIG_CLASS, 0)))
		.build()
}
