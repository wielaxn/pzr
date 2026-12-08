//! The Lua class `zombie.characters.BodyDamage.Thermoregulator.ThermalNode`: one of the body's temperature nodes that the temperature tab draws a part of the body
//! with. The simulation is not built (spec body temperature), so each part answers the numbers of the nearest part the stock's own was read for at rest in air of
//! 22 degrees (tests/oracle/ui/probes/W_wear_ui2.lua, run `wearui2`: six of the seventeen parts were read; the others take the numbers of the nearest of them).

use std::rc::Rc;

use pz_actors::body_parts::BodyPart;
use pz_lua::{ClassDef, Return};

use crate::support::client::state_class::{StateClass, object};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.characters.BodyDamage.Thermoregulator$ThermalNode";
pub const CLASS_NAME: &str = "ThermalNode";

const NUMBER_COUNT: usize = 21;

/// The number getters, in the order of the numbers of a reading.
const NUMBER_GETTERS: [&str; NUMBER_COUNT] = [
	"getBodyResponse",
	"getBodyResponseUI",
	"getBodyWetness",
	"getBodyWetnessUI",
	"getCelcius",
	"getClothingWetness",
	"getClothingWetnessUI",
	"getDistToCore",
	"getHeatDelta",
	"getHeatDeltaUI",
	"getInsulation",
	"getInsulationUI",
	"getPrimaryDelta",
	"getPrimaryDeltaUI",
	"getSecondaryDelta",
	"getSecondaryDeltaUI",
	"getSkinCelcius",
	"getSkinCelciusUI",
	"getSkinSurface",
	"getWindresist",
	"getWindresistUI",
];

/// Where `getDistToCore` and `getSkinSurface` stand in the numbers of a reading.
const DIST_TO_CORE_AT: usize = 7;
const SKIN_SURFACE_AT: usize = 18;

/// The flag getters: a node has a node below it, has a node above it, is the core.
const FLAG_GETTERS: [&str; 3] = ["hasDownstream", "hasUpstream", "isCore"];

/// What one read part answers: the numbers, then the three flags.
struct Reading {
	numbers: [f64; NUMBER_COUNT],
	flags: [bool; 3],
}

/// The six parts read, in this order: a hand, the upper torso, the head, a foot, the groin and a thigh.
const READINGS: [Reading; 6] = [
	Reading {
		numbers: [-0.07680870592594147, 0.46159565448760986, 0.0, 0.0, 34.85028076171875, 0.0, 0.0, 0.800000011920929, -0.03023150935769081, 0.4969768524169922, 0.0, 0.0, -0.15022705495357513, 0.42488646507263184, -0.0033903494477272034, 0.4983048141002655, 32.80488967895508, 0.49249574542045593, 0.009999999776482582, 0.0, 0.0],
		flags: [false, true, false],
	},
	Reading {
		numbers: [-0.04202040657401085, 0.4789898097515106, 0.0, 0.0, 36.89567565917969, 0.0, 0.0, 0.0, -0.3850073218345642, 0.46149927377700806, 0.4540000259876251, 0.11350000649690628, -0.08345947414636612, 0.45827025175094604, -0.0005813356256112456, 0.4997093379497528, 32.94614028930664, 0.4979284703731537, 0.18000000715255737, 0.10125000029802322, 0.025312500074505806],
		flags: [true, false, true],
	},
	Reading {
		numbers: [-0.04415270686149597, 0.4779236316680908, 0.0, 0.0, 34.915401458740234, 0.0, 0.0, 0.05000000074505806, -0.252395898103714, 0.47476041316986084, 0.0, 0.0, -0.0876324474811554, 0.4561837911605835, -0.0006729686283506453, 0.49966350197792053, 32.93512725830078, 0.4975048899650574, 0.07999999821186066, 0.0, 0.0],
		flags: [false, true, false],
	},
	Reading {
		numbers: [-0.08578481525182724, 0.4571076035499573, 0.0, 0.0, 34.88188171386719, 0.0, 0.0, 1.0, -0.022899407893419266, 0.49771004915237427, 1.347249984741211, 0.6736249923706055, -0.16691894829273224, 0.4165405333042145, -0.004650685004889965, 0.4976746439933777, 32.86808776855469, 0.49492645263671875, 0.019999999552965164, 0.5500000715255737, 0.27500003576278687],
		flags: [false, true, false],
	},
	Reading {
		numbers: [-0.054887253791093826, 0.47255638241767883, 0.0, 0.0, 34.906883239746094, 0.0, 0.0, 0.30000001192092896, -0.1477895826101303, 0.4852210283279419, 0.25049999356269836, 0.12524999678134918, -0.10849731415510178, 0.4457513391971588, -0.0012771942419931293, 0.49936139583587646, 32.918094635009766, 0.49684980511665344, 0.05999999865889549, 0.06004999950528145, 0.030024999752640724],
		flags: [true, true, false],
	},
	Reading {
		numbers: [-0.061394259333610535, 0.46930286288261414, 0.0, 0.0, 34.897483825683594, 0.0, 0.0, 0.44999998807907104, -0.21961376070976257, 0.47803860902786255, 0.25049999356269836, 0.12524999678134918, -0.1210162416100502, 0.439491868019104, -0.0017722744960337877, 0.49911385774612427, 32.899288177490234, 0.4961264729499817, 0.09000000357627869, 0.06004999950528145, 0.030024999752640724],
		flags: [true, true, false],
	},
];

/// The reading a part answers with: its own when it was read, else the nearest part's.
fn reading_of(part: BodyPart) -> &'static Reading {
	let at = match part {
		BodyPart::HandLeft
		| BodyPart::HandRight
		| BodyPart::ForearmLeft
		| BodyPart::ForearmRight
		| BodyPart::UpperArmLeft
		| BodyPart::UpperArmRight => 0,
		BodyPart::TorsoUpper | BodyPart::TorsoLower => 1,
		BodyPart::Head | BodyPart::Neck => 2,
		BodyPart::FootLeft | BodyPart::FootRight | BodyPart::LowerLegLeft | BodyPart::LowerLegRight => 3,
		BodyPart::Groin => 4,
		BodyPart::UpperLegLeft | BodyPart::UpperLegRight => 5,
	};
	&READINGS[at]
}

/// How far the part is from the core, as its node reads it (`BodyPart:getDistToCore`).
pub fn distance_to_core(part: BodyPart) -> f32 {
	reading_of(part).numbers[DIST_TO_CORE_AT] as f32
}

/// The skin surface of the part, as its node reads it (`BodyPart:getSkinSurface`).
pub fn skin_surface(part: BodyPart) -> f32 {
	reading_of(part).numbers[SKIN_SURFACE_AT] as f32
}

/// The node of a body part as an object (the object's number is the part's place in the game's order).
pub fn node_object(part: BodyPart) -> Return {
	let at = BodyPart::ALL.iter().position(|&known| known == part).unwrap_or_default();
	object(CLASS_NAME, at as u64)
}

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	let class = StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME);
	let class = NUMBER_GETTERS.iter().enumerate().fold(class, |class, (at, name)| {
		class.method(name, &[], "double", move |c| {
			let part = part_of(c.this_raw()?);
			Ok(Return::Double(reading_of(part).numbers[at]))
		})
	});
	let class = FLAG_GETTERS.iter().enumerate().fold(class, |class, (at, name)| {
		class.method(name, &[], "boolean", move |c| {
			let part = part_of(c.this_raw()?);
			Ok(Return::Bool(reading_of(part).flags[at]))
		})
	});
	class
		.method("getName", &[], "String", |c| {
			let part = part_of(c.this_raw()?);
			let text = c.state.texts.borrow().get_text_or_null(part.display_text_key(), &[]);
			Ok(Return::Text(text.unwrap_or_else(|| part.display_text_key().to_owned())))
		})
		.build()
}

fn part_of(raw: u64) -> BodyPart {
	BodyPart::ALL[(raw as usize).min(BodyPart::ALL.len() - 1)]
}
