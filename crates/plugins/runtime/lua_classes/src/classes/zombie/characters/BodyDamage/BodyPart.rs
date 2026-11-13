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
