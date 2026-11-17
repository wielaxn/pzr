//! The Lua class `zombie.iso.IsoPuddles`: the wet ground and the puddles (spec weather WP20).

use std::rc::Rc;

use pz_climate::puddles::puddle_values::PuddleId;
use pz_lua::{ClassDef, Constant, Return};

use crate::support::builder::ClassBuilder;
use crate::support::climate_objects::{ClimateObject, climate_object, with_climate};
use crate::support::host::Host;
use crate::support::params::INT;

pub const LONG_NAME: &str = "zombie.iso.IsoPuddles";
const CLASS_NAME: &str = "IsoPuddles";

pub fn build(host: &Rc<Host>) -> ClassDef {
	let b = ClassBuilder::new(host, CLASS_NAME, LONG_NAME)
		.static_fn("getInstance", &[], CLASS_NAME, |c| {
			climate_object(c.host, ClimateObject::Puddles)
		})
		.method("getPuddlesFloat", &[INT], "PuddlesFloat", |c| {
			match usize::try_from(c.int(0)).ok().and_then(PuddleId::from_index) {
				Some(id) => climate_object(c.host, ClimateObject::PuddleFloat(id.index() as u8)),
				None => Ok(Return::Null),
			}
		})
		.method("getRainIntensity", &[], "float", |c| {
			Ok(Return::Float(with_climate(c.host, |manager| {
				if manager.is_raining() {
					manager.value(
						pz_climate::types::float_channel_id::FloatChannelId::PrecipitationIntensity,
					)
				} else {
					0.0
				}
			})?))
		});
	let b = value_getter(b, "getWetGroundFinalValue", PuddleId::WetGround);
	let b = value_getter(b, "getPuddlesSizeFinalValue", PuddleId::PuddleSize);
	let b = value_getter(b, "getPuddlesSize", PuddleId::PuddleSize);
	let b = value_getter(b, "getMuddyPuddlesFinalValue", PuddleId::MuddyPuddles);
	with_constants(b.build())
}

fn value_getter(
	b: ClassBuilder,
	name: &str,
	id: PuddleId,
) -> ClassBuilder {
	b.method(name, &[], "float", move |c| {
		Ok(Return::Float(with_climate(c.host, |manager| {
			manager.puddles().float(id).final_value()
		})?))
	})
}

/// The numbers of the three puddle values (`IsoPuddles.FLOAT_*`).
fn with_constants(mut def: ClassDef) -> ClassDef {
	let numbers = [
		("FLOAT_WETGROUND", 0),
		("FLOAT_PUDDLESSIZE", 1),
		("FLOAT_MUDDYPUDDLES", 2),
		("FLOAT_MAX", 3),
	];
	def.constants
		.extend(numbers.map(|(name, value)| (name.to_owned(), Constant::Number(f64::from(value)))));
	def
}
