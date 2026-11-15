//! What a piece of clothing answers about itself that its script gives or that it never changes: the numbers of its warmth and its speed
//! modifiers, the flags the worn-clothing tooltip and the inventory's item menu read (measured on every clothing item of the build:
//! tests/oracle/items/s1_clothing_getters.lua, spec: sim/clothing.md).

use pz_lua::{Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::enums::{EnumClass, EnumValue};
use crate::support::host::fail;
use crate::support::item_calls::read_item;
use crate::support::item_script_value_members::{script_flag_or, script_number_or};
use crate::support::target::Target;

/// (member, script key, the answer when the script has no such key).
const SCRIPT_NUMBERS: [(&str, &str, f32); 8] = [
	("getNeckProtectionModifier", "neckprotectionmodifier", 1.0),
	("getInsulation", "insulation", 0.0),
	("getWindresistance", "windresistance", 0.0),
	("getWaterResistance", "waterresistance", 0.0),
	("getRunSpeedModifier", "runspeedmodifier", 1.0),
	("getCombatSpeedModifier", "combatspeedmodifier", 1.0),
	("getStompPower", "stomppower", 1.0),
	("getChanceToFall", "chancetofall", 0.0),
];

/// What the script's discomfort of a garment is multiplied by when the script is read: the stock's own script item answers 0.8 times the file's number
/// and the instance answers the same, a setter does nothing (measured: s1_item_look.lua rows `look.discomfort`; equal on all 343 items that give one).
pub const DISCOMFORT_SCALE: f64 = 0.8;

/// A script's discomfort number as the stock reads it: the file's number times 0.8, worked in double precision (0.2 gives the float 0.16).
pub fn scaled_discomfort(file_number: f32) -> f32 {
	(f64::from(file_number) * DISCOMFORT_SCALE) as f32
}

/// The share of a clothing item's dirt a day adds, the same for every item of the build.
const DIRTINESS_INCREASE_LEVEL: f32 = 0.0025;

// pzr:dev D590 a piece of clothing here has no holes, patches, blood or body heat: the counts and levels read 0 whatever happens to it
/// (member, the answer): what a piece of clothing never has here.
const NEVER_HAS: [(&str, f32); 5] = [
	("getHolesNumber", 0.0),
	("getPatchesNumber", 0.0),
	("getBloodlevel", 0.0),
	("getBloodLevelAdjustedLow", 0.0),
	("getBloodLevelAdjustedHigh", 0.0),
];

/// Adds the clothing numbers and flags to `Clothing`.
pub fn clothing_members(b: ClassBuilder) -> ClassBuilder {
	let b = SCRIPT_NUMBERS.into_iter().fold(b, |b, (member, key, default)| {
		b.method(member, &[], "float", move |c| {
			Ok(Return::Float(script_number_or(c, key, default)?))
		})
	});
	let b = NEVER_HAS.into_iter().fold(b, |b, (member, answer)| {
		b.method(member, &[], "float", move |_| Ok(Return::Float(answer)))
	});
	let b = b.method("getDiscomfortModifier", &[], "float", |c| {
		Ok(Return::Float(scaled_discomfort(script_number_or(c, "discomfortmodifier", 0.0)?)))
	});
	flags(b.method("getTemperature", &[], "float", |_| Ok(Return::Float(0.0))).method(
		"getClothingDirtynessIncreaseLevel",
		&[],
		"float",
		|_| Ok(Return::Float(DIRTINESS_INCREASE_LEVEL)),
	))
}

fn flags(b: ClassBuilder) -> ClassBuilder {
	b.method("getCoveredParts", &[], "ArrayList", |c| covered_parts(c))
	.method("getCanHaveHoles", &[], "boolean", |c| {
		Ok(Return::Bool(script_flag_or(c, "canhaveholes", true)?))
	})
	.method("isCosmetic", &[], "boolean", |c| {
		Ok(Return::Bool(script_flag_or(c, "cosmetic", false)?))
	})
	.method("isWet", &[], "boolean", |c| {
		Ok(Return::Bool(read_item(c, |item| item.fields().wetness() > 0.0)?))
	})
	.method("isTwoHandWeapon", &[], "boolean", |_| Ok(Return::Bool(false)))
	.method("canBe3DRender", &[], "boolean", |c| Ok(Return::Bool(can_be_drawn_as_a_model(c)?)))
}

/// Whether the garment is drawn as a model on the body: every garment but a hidden one with no bone to carry a model (the make-up, wounds and body
/// bandages). Equal on all 1,411 clothing items of the build (rows `clo.getters` of s1_clothing_getters.lua); fitted: one build, no hold-out, no mechanism.
fn can_be_drawn_as_a_model(c: &Ctx<'_, '_>) -> Result<bool, Exception> {
	let hidden = script_flag_or(c, "hidden", false)?;
	let name = read_item(c, |item| item.facts().clothing_item().map(str::to_owned))?;
	let world = c.host.world()?;
	let carried = match (world.item_data(), name) {
		(Ok(data), Some(name)) => data.clothing.get(&name).is_some_and(|look| look.has_attach_bone),
		_ => false,
	};
	Ok(!hidden || carried)
}

/// `getCoveredParts`: the `BloodBodyPartType` members the garment covers, in the order the stock lists them (tests/oracle/items/s1_clothing_getters.lua, rows
/// `clo.covered`).
fn covered_parts(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	let positions = read_item(c, |item| item.facts().cover().covered_parts().to_vec())?;
	let mut members = Vec::with_capacity(positions.len());
	for position in positions {
		let value = EnumValue {
			class: EnumClass::BloodBodyPartType,
			ordinal: position as u16,
		};
		let bits = c.host.bits_of(Target::Enum(value));
		let member = c.lua().make_object(bits, EnumClass::BloodBodyPartType.class_name());
		members.push(member.map_err(|why| fail(why.to_string()))?);
	}
	Ok(c.host.client().lists.make("ArrayList", members))
}
