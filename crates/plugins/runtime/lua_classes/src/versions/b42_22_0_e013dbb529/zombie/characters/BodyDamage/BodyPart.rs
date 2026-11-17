//! The Lua class `zombie.characters.BodyDamage.BodyPart`.
//!
//! Characters and the objects they hand out: `IsoPlayer`, `IsoZombie` (a stand-in that only has a position), the
//! statistics, moodles, experience, trait list, descriptor and body damage of a character.
//!
//! The behaviour is the world's (`pz-sim`): these methods turn Lua arguments into world calls and back. The names are
//! the Lua API's; what each rule does is in the sim specs (`spec/sim/body-skills.md`, `spec/sim/movement-combat.md`).

use std::rc::Rc;

use pz_lua::{ClassDef, Exception, ParamType, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::enums::{EnumClass, EnumValue};
use crate::support::host::{Host, fail};
use crate::support::params::{BOOLEAN, FLOAT, INT, nothing};
use crate::support::target::Target;
use crate::support::world_calls::WorldCalls;

pub const LONG_NAME: &str = "zombie.characters.BodyDamage.BodyPart";

/// The setters of one body part's injuries.
pub fn build(host: &Rc<Host>) -> ClassDef {
	let mut b = ClassBuilder::new(host, "BodyPart", LONG_NAME);
	for (name, field) in NUMBER_SETTERS {
		b = b.method(name, &[FLOAT], "void", move |c| {
			let (handle, part) = body_part_of(c)?;
			let world = c.host.world_mut()?;
			field(world.injuries_mut(handle).map_err(fail)?.part_mut(part), c.float32(0));
			nothing()
		});
	}
	for (name, field) in FLAG_SETTERS {
		b = b.method(name, &[BOOLEAN], "void", move |c| {
			let (handle, part) = body_part_of(c)?;
			let world = c.host.world_mut()?;
			field(world.injuries_mut(handle).map_err(fail)?.part_mut(part), c.bool(0));
			nothing()
		});
	}
	for (name, field) in NUMBER_GETTERS {
		b = b.method(name, &[], "float", move |c| Ok(Return::Float(injury_of(c, field)?)));
	}
	// pzr:dev D1231 a wound's flag (scratched, cut, bitten, bleeding) reads true while its time is above 0; the flags are not stored apart from the times
	for (name, flag) in WOUND_FLAGS {
		b = b.method(name, &[], "boolean", move |c| Ok(Return::Bool(injury_of(c, flag)?)));
	}
	// pzr:dev D1232 the poultice strengths (plantain, comfrey, garlic) read 0: no rule applies a poultice to a part yet
	for name in POULTICE_FACTORS {
		b = b.method(name, &[], "float", |_| Ok(Return::Float(NO_AMOUNT)));
	}
	// Bandaging and a bullet take more arguments (how long the bandage lasts and of what kind, how deep the bullet
	// sits); the movement rules read only whether the part is bandaged or holds a bullet (spec movement-combat V6).
	b.method("setBandaged", &[BOOLEAN, FLOAT, BOOLEAN, ParamType::Text], "void", |c| {
		let (handle, part) = body_part_of(c)?;
		let world = c.host.world_mut()?;
		world.injuries_mut(handle).map_err(fail)?.part_mut(part).bandaged = c.bool(0);
		nothing()
	})
	.method("setHaveBullet", &[BOOLEAN, INT], "void", |c| {
		let (handle, part) = body_part_of(c)?;
		let world = c.host.world_mut()?;
		world.injuries_mut(handle).map_err(fail)?.part_mut(part).has_bullet = c.bool(0);
		nothing()
	})
	// pzr:dev D355 the pain of a part is its added pain only; the pain of the wounds themselves is not modelled
	.method("getPain", &[], "float", |c| {
		let (handle, part) = body_part_of(c)?;
		let world = c.host.world()?;
		let pain = world.injuries_mut(handle).map_err(fail)?.part(part).additional_pain;
		Ok(Return::Float(pain))
	})
	.method("getType", &[], "BodyPartType", |c| {
		let (_, part) = body_part_of(c)?;
		let ordinal = pz_actors::body_parts::BodyPart::ALL.iter().position(|&known| known == part);
		let member = EnumValue {
			class: EnumClass::BodyPartType,
			ordinal: ordinal.unwrap_or_default() as u16,
		};
		let world = c.host.world()?;
		Ok(c.host.object(&world, Target::Enum(member)))
	})
	// pzr:dev D591 the health of a body part reads 100 whatever its wounds: no rule lowers it yet (as the overall health, D295)
	.method("getHealth", &[], "float", |_| Ok(Return::Float(FULL_PART_HEALTH)))
	.method("getStiffness", &[], "float", |_| Ok(Return::Float(NO_AMOUNT)))
	// pzr:dev D1233 a burn never needs washing and was never washed: no rule makes a burn dirty yet
	.method("isNeedBurnWash", &[], "boolean", |_| Ok(Return::Bool(false)))
	.method("getLastTimeBurnWash", &[], "float", |_| Ok(Return::Float(NO_AMOUNT)))
	// pzr:dev D1234 the kind of a bandage and of a splint are not stored: a bandaged or splinted part names no item
	.method("getBandageType", &[], "String", |_| Ok(Return::Null))
	.method("getSplintItem", &[], "String", |_| Ok(Return::Null))
	.method("getWoundInfectionLevel", &[], "float", |_| Ok(Return::Float(NO_AMOUNT)))
	.method("getBandageLife", &[], "float", |_| Ok(Return::Float(NO_AMOUNT)))
	.method("stitched", &[], "boolean", |c| Ok(Return::Bool(injury_of(c, |injury| injury.stitch_time > 0.0)?)))
	.method("isInfectedWound", &[], "boolean", |c| Ok(Return::Bool(injury_of(c, |injury| injury.infected)?)))
	.method("isBurnt", &[], "boolean", |c| Ok(Return::Bool(injury_of(c, |injury| injury.burn_time > 0.0)?)))
	.method("haveBullet", &[], "boolean", |c| Ok(Return::Bool(injury_of(c, |injury| injury.has_bullet)?)))
	.method("haveGlass", &[], "boolean", |c| Ok(Return::Bool(injury_of(c, |injury| injury.has_glass)?)))
	.method("HasInjury", &[], "boolean", |c| {
		Ok(Return::Bool(injury_of(c, |injury| injury.counts_as_injured())?))
	})
	.method("bandaged", &[], "boolean", |c| {
		Ok(Return::Bool(injury_of(c, |injury| injury.bandaged)?))
	})
	.method("isDeepWounded", &[], "boolean", |c| {
		Ok(Return::Bool(injury_of(c, |injury| injury.deep_wounded)?))
	})
	.method("setSplint", &[BOOLEAN, FLOAT], "void", |c| {
		let (handle, part) = body_part_of(c)?;
		let world = c.host.world_mut()?;
		let mut injuries = world.injuries_mut(handle).map_err(fail)?;
		let injury = injuries.part_mut(part);
		injury.splinted = c.bool(0);
		injury.splint_factor = c.float32(1);
		nothing()
	})
	.build()
}

/// The stiffness, wound infection and bandage life of a part no rule has changed: none.
const NO_AMOUNT: f32 = 0.0;

/// The health of a body part no wound has touched.
const FULL_PART_HEALTH: f32 = 100.0;

/// What `read` makes of the injuries of the part the call was made on.
fn injury_of<R>(
	c: &Ctx<'_, '_>,
	read: impl FnOnce(&pz_actors::body_parts::PartInjury) -> R,
) -> Result<R, Exception> {
	let (handle, part) = body_part_of(c)?;
	let world = c.host.world()?;
	let injuries = world.injuries_mut(handle).map_err(fail)?;
	Ok(read(injuries.part(part)))
}

fn body_part_of(
	c: &Ctx<'_, '_>
) -> Result<(pz_entities::hecs::Entity, pz_actors::body_parts::BodyPart), Exception> {
	match c.this()? {
		Target::BodyPart(handle, part) => Ok((handle, part)),
		_ => Err(fail("not a body part")),
	}
}

type NumberField = fn(&mut pz_actors::body_parts::PartInjury, f32);

type FlagField = fn(&mut pz_actors::body_parts::PartInjury, bool);

type NumberRead = fn(&pz_actors::body_parts::PartInjury) -> f32;

type FlagRead = fn(&pz_actors::body_parts::PartInjury) -> bool;

const WOUND_FLAGS: [(&str, FlagRead); 5] = [
	("scratched", |i| i.scratch_time > 0.0),
	("isCut", |i| i.cut_time > 0.0),
	("bitten", |i| i.bite_time > 0.0),
	("bleeding", |i| i.bleeding_time > 0.0),
	("deepWounded", |i| i.deep_wounded),
];

/// The poultice strengths a part could carry, each a number of 0 to 1 in the original.
const POULTICE_FACTORS: [&str; 3] = ["getPlantainFactor", "getComfreyFactor", "getGarlicFactor"];

const NUMBER_GETTERS: [(&str, NumberRead); 10] = [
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
];

const NUMBER_SETTERS: [(&str, NumberField); 8] = [
	("setScratchTime", |i, v| i.scratch_time = v),
	("setCutTime", |i, v| i.cut_time = v),
	("setBurnTime", |i, v| i.burn_time = v),
	("setDeepWoundTime", |i, v| i.deep_wound_time = v),
	("setBiteTime", |i, v| i.bite_time = v),
	("setFractureTime", |i, v| i.fracture_time = v),
	("setStitchTime", |i, v| i.stitch_time = v),
	("setAdditionalPain", |i, v| i.additional_pain = v),
];

const FLAG_SETTERS: [(&str, FlagField); 2] =
	[("setDeepWounded", |i, v| i.deep_wounded = v), ("setHaveGlass", |i, v| i.has_glass = v)];
