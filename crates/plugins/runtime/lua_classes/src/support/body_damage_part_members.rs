//! What the shipped Lua and the scripts ask of the whole body about its parts: the wounds and the bandage by part index, the injuries test and the
//! cold the debug calls set (spec ui/body-and-moodles section 4, injury-medicine W1, D4).

use pz_actors::body_health::body_state::BodyHealth;
use pz_actors::body_health::script_wounds::ScriptWound;
use pz_actors::body_health::sick_moodle::apparent_infection;
use pz_actors::body_health::treatment::set_bandaged;
use pz_actors::body_parts::BodyPart;
use pz_actors::extra_stats::ExtraStats;
use pz_lua::{Exception, ParamType, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::host::fail;
use crate::support::params::{BOOLEAN, FLOAT, INT, nothing};
use crate::support::world_calls::WorldCalls;

/// The part the index names, in the game's order.
fn part_at(c: &Ctx<'_, '_>, index: usize) -> Result<BodyPart, Exception> {
	let at = usize::try_from(c.int(index)).map_err(|_| fail("a part index is not negative"))?;
	BodyPart::ALL
		.get(at)
		.copied()
		.ok_or_else(|| fail("no body part has this index"))
}

/// `BodyDamage:SetCut(index, on)` and the likes: make the wound on the part, or clear its flag.
fn wound_by_index(
	b: ClassBuilder,
	name: &'static str,
	wound: ScriptWound,
	clear: fn(&mut pz_actors::body_parts::PartInjury),
) -> ClassBuilder {
	b.method(name, &[INT, BOOLEAN], "void", move |c| {
		let (character, part) = (c.this_character()?, part_at(c, 0)?);
		if c.bool(1) {
			c.host
				.world_mut()?
				.make_wound(character, part, wound)
				.map_err(fail)?;
		} else {
			let world = c.host.world()?;
			clear(world.injuries_mut(character).map_err(fail)?.part_mut(part));
		}
		nothing()
	})
}

/// Sets one cold number of the body.
fn set_cold(
	b: ClassBuilder,
	name: &'static str,
	param: ParamType,
	set: fn(&mut pz_actors::body_health::body_state::ColdState, &Ctx<'_, '_>),
) -> ClassBuilder {
	b.method(name, &[param], "void", move |c| {
		let character = c.this_character()?;
		c.host
			.world_mut()?
			.change_part(character, |body: &mut BodyHealth| set(&mut body.cold, c))
			.map_err(fail)?;
		nothing()
	})
}

/// The calls of the body on its parts by index, the injuries test and the cold.
pub fn body_damage_part_members(b: ClassBuilder) -> ClassBuilder {
	let b = wound_by_index(b, "SetScratched", ScriptWound::ZombieScratch, |i| {
		i.scratched = false
	});
	let b = wound_by_index(b, "SetCut", ScriptWound::PlainCut, |i| i.cut = false);
	let b = wound_by_index(b, "SetBitten", ScriptWound::Bite, |i| i.bitten = false);
	let b = set_cold(b, "setHasACold", BOOLEAN, |cold, c| {
		cold.has_a_cold = c.bool(0)
	});
	let b = set_cold(b, "setCatchACold", FLOAT, |cold, c| {
		cold.catch_a_cold = c.float32(0)
	});
	let b = set_cold(b, "setColdStrength", FLOAT, |cold, c| {
		cold.strength = c.float32(0)
	});
	let b = set_cold(b, "setTimeToSneezeOrCough", INT, |cold, c| {
		cold.time_to_sneeze_or_cough = c.int32(0)
	});
	b.method("SetBleeding", &[INT, BOOLEAN], "void", |c| {
		let (character, part) = (c.this_character()?, part_at(c, 0)?);
		let world = c.host.world()?;
		world
			.injuries_mut(character)
			.map_err(fail)?
			.part_mut(part)
			.bleeding = c.bool(1);
		nothing()
	})
	.method(
		"SetBandaged",
		&[INT, BOOLEAN, FLOAT, BOOLEAN, ParamType::Text],
		"void",
		|c| {
			let (character, part) = (c.this_character()?, part_at(c, 0)?);
			let (bandaged, life, alcoholic) = (c.bool(1), c.float32(2), c.bool(3));
			let kind = c.text(4)?.to_owned();
			let world = c.host.world()?;
			let mut injuries = world.injuries_mut(character).map_err(fail)?;
			set_bandaged(injuries.part_mut(part), bandaged, life, alcoholic, &kind);
			nothing()
		},
	)
	.method("setScratchedWindow", &[BOOLEAN], "void", |c| {
		let character = c.this_character()?;
		if c.bool(0) {
			c.host
				.world_mut()?
				.make_window_scratch(character)
				.map_err(fail)?;
		}
		nothing()
	})
	.method("HasInjury", &[], "boolean", |c| {
		let character = c.this_character()?;
		let world = c.host.world()?;
		let injuries = world.injuries_mut(character).map_err(fail)?;
		Ok(Return::Bool(
			BodyPart::ALL
				.iter()
				.any(|&part| injuries.part(part).counts_as_injured()),
		))
	})
	.method("isInfected", &[], "boolean", |c| {
		let character = c.this_character()?;
		let body = c
			.host
			.world()?
			.part::<BodyHealth>(character)
			.map_err(fail)?;
		Ok(Return::Bool(body.infection.infected))
	})
	.method("setInfected", &[BOOLEAN], "void", |c| {
		let (character, on) = (c.this_character()?, c.bool(0));
		c.host
			.world_mut()?
			.set_infected(character, on)
			.map_err(fail)?;
		nothing()
	})
	.method("getHealthFromFoodTimer", &[], "float", |c| {
		let character = c.this_character()?;
		let body = c
			.host
			.world()?
			.part::<BodyHealth>(character)
			.map_err(fail)?;
		Ok(Return::Float(body.food_eaten_timer))
	})
	.method("setHealthFromFoodTimer", &[FLOAT], "void", |c| {
		let (character, timer) = (c.this_character()?, c.float32(0));
		c.host
			.world_mut()?
			.change_part(character, |body: &mut BodyHealth| {
				body.food_eaten_timer = timer
			})
			.map_err(fail)?;
		nothing()
	})
	.method("getApparentInfectionLevel", &[], "float", |c| {
		let character = c.this_character()?;
		let extra = c
			.host
			.world()?
			.part::<ExtraStats>(character)
			.map_err(fail)?;
		Ok(Return::Float(apparent_infection(&extra)))
	})
	.method("getRemotePainLevel", &[], "int", |c| {
		c.this_character()?;
		// pzr:dev D1730 a single-player body has no remote copy, so the remote Pain level reads 0
		Ok(Return::Int(0))
	})
}
