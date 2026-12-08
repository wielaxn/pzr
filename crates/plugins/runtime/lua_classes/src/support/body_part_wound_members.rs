//! The wounds a script makes on a body part and the calls that clear one (spec injury-medicine W1, W4; the draws of probes i2, i5 and i16).

use pz_actors::body_health::script_wounds::ScriptWound;
use pz_actors::body_parts::PartInjury;
use pz_lua::{Exception, ParamType};

use crate::support::body_part_access::{body_part_of, change_injury, read_injury};
use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::host::fail;
use crate::support::params::{BOOLEAN, FLOAT, INT, nothing};

/// Makes the wound on the part the call was made on.
fn make(c: &Ctx<'_, '_>, wound: ScriptWound) -> Result<(), Exception> {
	let (character, part) = body_part_of(c)?;
	c.host
		.world_mut()?
		.make_wound(character, part, wound)
		.map_err(fail)
}

/// A wound-flag setter: makes the wound when the flag is set, clears the flag when it is not.
fn maker_or_clearer(
	b: ClassBuilder,
	name: &'static str,
	params: &[ParamType],
	wound: impl Fn(&Ctx<'_, '_>) -> ScriptWound + 'static,
	clear: fn(&mut PartInjury),
) -> ClassBuilder {
	b.method(name, params, "void", move |c| {
		if c.bool(0) {
			make(c, wound(c))?;
		} else {
			change_injury(c, clear)?;
		}
		nothing()
	})
}

/// `setScratched(on, other)`, `SetScratchedWeapon`, `SetScratchedWindow`, `setCut`, `SetBitten` and the makers of the other kinds of wound.
pub fn body_part_wound_members(b: ClassBuilder) -> ClassBuilder {
	let b = maker_or_clearer(
		b,
		"setScratched",
		&[BOOLEAN, BOOLEAN],
		|c| {
			if c.bool(1) {
				ScriptWound::PlainScratch
			} else {
				ScriptWound::ZombieScratch
			}
		},
		|injury| injury.scratched = false,
	);
	let b = maker_or_clearer(
		b,
		"SetScratchedWeapon",
		&[BOOLEAN],
		|_| ScriptWound::WeaponScratch,
		|injury| injury.scratched = false,
	);
	let b = maker_or_clearer(
		b,
		"SetScratchedWindow",
		&[BOOLEAN],
		|_| ScriptWound::WindowScratch,
		|injury| injury.scratched = false,
	);
	let b = maker_or_clearer(
		b,
		"setCut",
		&[BOOLEAN],
		|_| ScriptWound::PlainCut,
		|injury| injury.cut = false,
	);
	let b = maker_or_clearer(
		b,
		"setCut",
		&[BOOLEAN, BOOLEAN],
		|c| {
			if c.bool(1) {
				ScriptWound::PlainCut
			} else {
				ScriptWound::ZombieCut
			}
		},
		|injury| injury.cut = false,
	);
	let b = maker_or_clearer(
		b,
		"SetBitten",
		&[BOOLEAN],
		|_| ScriptWound::Bite,
		|injury| injury.bitten = false,
	);
	b.method("generateDeepWound", &[], "void", |c| {
		make(c, ScriptWound::DeepWound)?;
		nothing()
	})
	.method("generateDeepShardWound", &[], "void", |c| {
		make(c, ScriptWound::DeepShardWound)?;
		nothing()
	})
	.method("damageFromFirearm", &[FLOAT], "void", |c| {
		make(c, ScriptWound::Bullet)?;
		nothing()
	})
	.method("setHaveBullet", &[BOOLEAN, INT], "void", |c| {
		let has_bullet = read_injury(c, |injury| injury.has_bullet)?;
		if c.bool(0) {
			make(c, ScriptWound::Bullet)?;
		} else if has_bullet {
			let doctor_level = c.int(1).clamp(0, i64::from(u8::MAX)) as u8;
			make(c, ScriptWound::BulletRemoval { doctor_level })?;
		}
		nothing()
	})
	.method("setBurned", &[], "void", |c| {
		make(c, ScriptWound::Burn)?;
		nothing()
	})
	.method("generateFracture", &[FLOAT], "void", |c| {
		make(c, ScriptWound::Fracture(c.float32(0)))?;
		nothing()
	})
	.method("generateFractureNew", &[FLOAT], "void", |c| {
		make(c, ScriptWound::Fracture(c.float32(0)))?;
		nothing()
	})
	.method("RestoreToFullHealth", &[], "void", |c| {
		change_injury(c, |injury| *injury = PartInjury::default())?;
		nothing()
	})
}
