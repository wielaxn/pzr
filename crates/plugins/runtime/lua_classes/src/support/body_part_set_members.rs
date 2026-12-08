//! What the shipped Lua and the scripts set on a body part: the wound times, the flags, the treatment state and the numbers the actions share
//! (spec ui/body-and-moodles section 4, injury-medicine W1, D4, D5, D7).

use pz_actors::body_health::treatment::{set_bandaged, set_splint, set_stitched};
use pz_actors::body_parts::PartInjury;
use pz_actors::body_parts::short_text::ShortText;

use crate::support::body_part_access::change_injury;
use crate::support::builder::ClassBuilder;
use pz_lua::ParamType;

use crate::support::params::{BOOLEAN, FLOAT, nothing};

type NumberSet = fn(&mut PartInjury, f32);
type FlagSet = fn(&mut PartInjury, bool);
type TextSet = fn(&mut PartInjury, ShortText);

const NUMBER_SETS: [(&str, NumberSet); 20] = [
	("SetHealth", |i, v| i.health = v),
	("setScratchTime", |i, v| i.scratch_time = v),
	("setCutTime", |i, v| i.cut_time = v),
	("setBurnTime", |i, v| i.burn_time = v),
	("setDeepWoundTime", |i, v| i.deep_wound_time = v),
	("setBiteTime", |i, v| i.bite_time = v),
	("setFractureTime", |i, v| i.fracture_time = v),
	("setStitchTime", |i, v| i.stitch_time = v),
	("setBleedingTime", |i, v| i.bleeding_time = v),
	("setAdditionalPain", |i, v| i.additional_pain = v),
	("setAlcoholLevel", |i, v| i.alcohol_level = v),
	("setGarlicFactor", |i, v| i.garlic_factor = v),
	("setPlantainFactor", |i, v| i.plantain_factor = v),
	("setComfreyFactor", |i, v| i.comfrey_factor = v),
	("setStiffness", |i, v| i.stiffness = v),
	("setWetness", |i, v| i.wetness = v),
	("setLastTimeBurnWash", |i, v| i.last_time_burn_washed = v),
	("setBandageLife", |i, v| i.bandage_life = v),
	("setSplintFactor", |i, v| i.splint_factor = v),
	("setWoundInfectionLevel", |i, v| i.wound_infection_level = v),
];

const FLAG_SETS: [(&str, FlagSet); 12] = [
	("setBleeding", |i, v| i.bleeding = v),
	("setHaveGlass", |i, v| i.has_glass = v),
	("setInfectedWound", |i, v| i.wound_infected = v),
	("setNeedBurnWash", |i, v| i.burn_needs_washing = v),
	("setGetBandageXp", |i, v| i.bandage_xp_due = v),
	("setGetStitchXp", |i, v| i.stitch_xp_due = v),
	("setGetSplintXp", |i, v| i.splint_xp_due = v),
	("SetInfected", |i, v| i.zombie_infected = v),
	("SetFakeInfected", |i, v| i.fake_infected = v),
	("setStitched", |i, v| set_stitched(i, v)),
	("setDeepWounded", set_deep_wounded),
	("SetBleedingStemmed", |i, v| i.bleeding &= !v),
];

const TEXT_SETS: [(&str, TextSet); 3] = [
	("setBandageType", |i, v| i.bandage_type = v),
	("setSplintItem", |i, v| i.splint_item = v),
	("setManipulatingUsername", |i, v| {
		i.manipulating_username = v
	}),
];

/// A script that sets the deep-wound flag also sets the bleeding flag, and clears it only on the deep wound's own flag (measured: probe i2).
fn set_deep_wounded(injury: &mut PartInjury, deep_wounded: bool) {
	injury.deep_wounded = deep_wounded;
	if deep_wounded {
		injury.bleeding = true;
	}
}

/// The setters of a part, and the calls that treat it: a bandage, a splint.
pub fn body_part_set_members(mut b: ClassBuilder) -> ClassBuilder {
	for (name, set) in NUMBER_SETS {
		b = b.method(name, &[FLOAT], "void", move |c| {
			let value = c.float32(0);
			change_injury(c, |injury| set(injury, value))?;
			nothing()
		});
	}
	for (name, set) in FLAG_SETS {
		b = b.method(name, &[BOOLEAN], "void", move |c| {
			let value = c.bool(0);
			change_injury(c, |injury| set(injury, value))?;
			nothing()
		});
	}
	for (name, set) in TEXT_SETS {
		b = b.method(name, &[ParamType::Text], "void", move |c| {
			let text = ShortText::new(c.text(0)?);
			change_injury(c, |injury| set(injury, text))?;
			nothing()
		});
	}
	b.method(
		"setBandaged",
		&[BOOLEAN, FLOAT, BOOLEAN, ParamType::Text],
		"void",
		|c| {
			let (bandaged, life, alcoholic) = (c.bool(0), c.float32(1), c.bool(2));
			let kind = c.text(3)?.to_owned();
			change_injury(c, |injury| {
				set_bandaged(injury, bandaged, life, alcoholic, &kind)
			})?;
			nothing()
		},
	)
	.method("setSplint", &[BOOLEAN, FLOAT], "void", |c| {
		let (splinted, factor) = (c.bool(0), c.float32(1));
		change_injury(c, |injury| set_splint(injury, splinted, factor))?;
		nothing()
	})
}
