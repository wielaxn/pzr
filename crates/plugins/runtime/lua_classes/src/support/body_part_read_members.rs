//! What the shipped Lua reads of a body part: the wound times and flags, the treatment state and the numbers the actions and the panels share
//! (spec ui/body-and-moodles section 4, injury-medicine W1, D1 to D16).

use pz_actors::body_health::pain_statistic::part_pain;
use pz_actors::body_parts::PartInjury;
use pz_lua::Return;

use crate::support::body_part_access::{body_part_of, read_injury};
use crate::support::builder::ClassBuilder;

type NumberRead = fn(&PartInjury) -> f32;
type FlagRead = fn(&PartInjury) -> bool;
type TextRead = fn(&PartInjury) -> &str;

const NUMBER_READS: [(&str, NumberRead); 22] = [
	("getHealth", |i| i.health),
	("getScratchTime", |i| i.scratch_time),
	("getCutTime", |i| i.cut_time),
	("getBurnTime", |i| i.burn_time),
	("getDeepWoundTime", |i| i.deep_wound_time),
	("getBiteTime", |i| i.bite_time),
	("getFractureTime", |i| i.fracture_time),
	("getBleedingTime", |i| i.bleeding_time),
	("getAdditionalPain", |i| i.additional_pain),
	("getSplintFactor", |i| i.splint_factor),
	("getStitchTime", |i| i.stitch_time),
	("getBandageLife", |i| i.bandage_life),
	("getWoundInfectionLevel", |i| i.wound_infection_level),
	("getAlcoholLevel", |i| i.alcohol_level),
	("getGarlicFactor", |i| i.garlic_factor),
	("getPlantainFactor", |i| i.plantain_factor),
	("getComfreyFactor", |i| i.comfrey_factor),
	("getStiffness", |i| i.stiffness),
	("getWetness", |i| i.wetness),
	("getLastTimeBurnWash", |i| i.last_time_burn_washed),
	("getPain", |i| part_pain(i) as f32),
	("getBandageNeededDamageLevel", needed_bandage_level),
];

const FLAG_READS: [(&str, FlagRead); 21] = [
	("scratched", |i| i.scratched),
	("isCut", |i| i.cut),
	("bitten", |i| i.bitten),
	("bleeding", |i| i.bleeding),
	("deepWounded", |i| i.deep_wounded),
	("isDeepWounded", |i| i.deep_wounded),
	("stitched", |i| i.stitched),
	("bandaged", |i| i.bandaged),
	("isBandageDirty", |i| i.bandaged && i.bandage_is_dirty()),
	("haveBullet", |i| i.has_bullet),
	("haveGlass", |i| i.has_glass),
	("isBurnt", |i| i.burn_time > 0.0),
	("isInfectedWound", |i| i.wound_infected || i.zombie_infected),
	("IsInfected", |i| i.zombie_infected),
	("IsFakeInfected", |i| i.fake_infected),
	("isNeedBurnWash", |i| i.burn_needs_washing),
	("isGetBandageXp", |i| i.bandage_xp_due),
	("isGetStitchXp", |i| i.stitch_xp_due),
	("isGetSplintXp", |i| i.splint_xp_due),
	("isSplint", |i| i.splinted),
	("HasInjury", |i| i.counts_as_injured()),
];

const TEXT_READS: [(&str, TextRead); 3] = [
	("getBandageType", |i| i.bandage_type.as_str()),
	("getSplintItem", |i| i.splint_item.as_str()),
	("manipulatingUsername", |i| i.manipulating_username.as_str()),
];

// pzr:dev D1732 the doctor's menu number is built as the largest wound time, bleeding time or wound infection level of the part; the original's formula is not known
/// The level the doctor's menu reads to decide whether the part needs a bandage: the largest wound time or bleeding time the part carries, 0 when
/// it carries no wound, does not bleed and is not infected, and a wound infection's level when only that is there.
fn needed_bandage_level(part: &PartInjury) -> f32 {
	let wounds = [
		part.scratch_time,
		part.cut_time,
		part.bite_time,
		part.burn_time,
		part.deep_wound_time,
		part.bleeding_time,
		part.wound_infection_level,
	];
	wounds.into_iter().fold(0.0, f32::max)
}

/// The getters of a part: numbers, flags and texts from the part's injuries and its place in the body.
pub fn body_part_read_members(mut b: ClassBuilder) -> ClassBuilder {
	for (name, read) in NUMBER_READS {
		b = b.method(name, &[], "float", move |c| {
			Ok(Return::Float(read_injury(c, read)?))
		});
	}
	for (name, read) in FLAG_READS {
		b = b.method(name, &[], "boolean", move |c| {
			Ok(Return::Bool(read_injury(c, read)?))
		});
	}
	for (name, read) in TEXT_READS {
		b = b.method(name, &[], "String", move |c| {
			let text = read_injury(c, |injury| read(injury).to_owned())?;
			Ok(if text.is_empty() {
				Return::Null
			} else {
				Return::Text(text)
			})
		});
	}
	b.method("getIndex", &[], "int", |c| {
		Ok(Return::Int(body_part_of(c)?.1.index() as i64))
	})
}
