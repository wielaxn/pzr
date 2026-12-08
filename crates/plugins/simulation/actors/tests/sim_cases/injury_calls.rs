//! The calls of a scenario on the body damage and its parts (spec injury-medicine, "Harness"): the setters the oracle's probes use to
//! make wounds, and the reads.

use pz_actors::body_health::treatment::{set_bandaged, set_splint, set_stitched};
use pz_actors::body_health::wound_kinds::WoundKind;
use pz_actors::body_parts::{BodyPart, PartInjury};
use serde_json::Value;

use crate::player::ScenarioPlayer;
use crate::scenario::{Outcome, number, number_arg, text};

/// The time a wound made by a script call without a time starts with: the engine draws one, and a case that cares sets its own afterwards.
fn starting_time(kind: WoundKind) -> f32 {
	match kind {
		WoundKind::Scratch => 10.0,
		WoundKind::Cut => 15.0,
		WoundKind::DeepWound => 17.5,
		WoundKind::Bite => 65.0,
		WoundKind::Burn => 75.0,
		WoundKind::Fracture => 30.0,
	}
}

pub(crate) fn start_wound(
	injury: &mut PartInjury,
	kind: WoundKind,
) {
	if injury.wound_time(kind) <= 0.0 {
		*injury.wound_time_mut(kind) = starting_time(kind);
	}
}

fn flag(value: bool) -> Outcome {
	number(f64::from(u8::from(value)))
}

fn body_part_type(name: &str) -> Result<BodyPart, String> {
	let part = name.strip_prefix("BodyPartType.").ok_or_else(|| format!("unknown part {name}"))?;
	BodyPart::from_name(part).ok_or_else(|| format!("unknown part {name}"))
}

/// A call on the body damage object.
pub fn call_body_damage(
	player: &mut ScenarioPlayer,
	function: &str,
	args: &[Value],
) -> Result<Outcome, String> {
	match function {
		"getBodyPart" => Ok(Outcome::Part(body_part_type(text(args, 0)?)?)),
		"calculateOverallHealth" => {
			player.body.overall = player.injuries.overall_health();
			player.dead |= player.body.overall <= 0.0;
			Ok(Outcome::Nothing)
		}
		"getOverallBodyHealth" | "getHealth" => Ok(number(f64::from(player.body.overall))),
		"ReduceGeneralHealth" => {
			player.injuries.reduce_general_health(number_arg(args, 0)?);
			Ok(Outcome::Nothing)
		}
		"getNumPartsBleeding" => {
			let flagged =
				BodyPart::ALL.iter().filter(|&&part| player.injuries.part(part).bleeding).count();
			Ok(number(flagged as f64))
		}
		other => Err(format!("call `{other}` is not supported on the body damage")),
	}
}

/// A call on one body part.
pub fn call_part(
	player: &mut ScenarioPlayer,
	part: BodyPart,
	function: &str,
	args: &[Value],
) -> Result<Outcome, String> {
	let injury = player.injuries.part_mut(part);
	if let Some(outcome) = part_reads(injury, function) {
		return Ok(outcome);
	}
	match function {
		"SetHealth" => injury.health = number_arg(args, 0)? as f32,
		"setBleeding" => injury.bleeding = bool_arg(args, 0)?,
		"setBleedingTime" => injury.bleeding_time = number_arg(args, 0)? as f32,
		"setAdditionalPain" => injury.additional_pain = number_arg(args, 0)? as f32,
		"setInfectedWound" => injury.wound_infected = bool_arg(args, 0)?,
		"setWoundInfectionLevel" => injury.wound_infection_level = number_arg(args, 0)? as f32,
		"setAlcoholLevel" => injury.alcohol_level = number_arg(args, 0)? as f32,
		"setGarlicFactor" => injury.garlic_factor = number_arg(args, 0)? as f32,
		"setHaveGlass" => injury.has_glass = bool_arg(args, 0)?,
		_ => return call_wound_maker(injury, function, args),
	}
	Ok(Outcome::Nothing)
}

fn part_reads(
	injury: &PartInjury,
	function: &str,
) -> Option<Outcome> {
	let value = match function {
		"getHealth" => f64::from(injury.health),
		"getBleedingTime" => f64::from(injury.bleeding_time),
		"getScratchTime" => f64::from(injury.scratch_time),
		"getCutTime" => f64::from(injury.cut_time),
		"getDeepWoundTime" => f64::from(injury.deep_wound_time),
		"getBiteTime" => f64::from(injury.bite_time),
		"getBurnTime" => f64::from(injury.burn_time),
		"getFractureTime" => f64::from(injury.fracture_time),
		"getPain" => pz_actors::body_health::pain_statistic::part_pain(injury),
		"getWoundInfectionLevel" => f64::from(injury.wound_infection_level),
		"getAlcoholLevel" => f64::from(injury.alcohol_level),
		"getGarlicFactor" => f64::from(injury.garlic_factor),
		"getBandageLife" => f64::from(injury.bandage_life),
		"isInfectedWound" => f64::from(u8::from(injury.wound_infected)),
		"isBandageDirty" => f64::from(u8::from(injury.bandage_is_dirty())),
		"bandaged" => f64::from(u8::from(injury.bandaged)),
		_ => return None,
	};
	Some(number(value))
}

fn call_wound_maker(
	injury: &mut PartInjury,
	function: &str,
	args: &[Value],
) -> Result<Outcome, String> {
	match function {
		"setScratched" => set_wound(injury, WoundKind::Scratch, bool_arg(args, 0)?, false),
		"setCut" => set_wound(injury, WoundKind::Cut, bool_arg(args, 0)?, true),
		"SetBitten" => set_wound(injury, WoundKind::Bite, bool_arg(args, 0)?, true),
		"setBurned" => start_wound(injury, WoundKind::Burn),
		"generateDeepWound" | "generateDeepShardWound" => {
			injury.bleeding = true;
			injury.deep_wounded = true;
			start_wound(injury, WoundKind::DeepWound);
			injury.has_glass |= function == "generateDeepShardWound";
		}
		"generateFracture" => injury.fracture_time = number_arg(args, 0)? as f32,
		"setScratchTime" => injury.scratch_time = number_arg(args, 0)? as f32,
		"setCutTime" => injury.cut_time = number_arg(args, 0)? as f32,
		"setDeepWoundTime" => injury.deep_wound_time = number_arg(args, 0)? as f32,
		"setBiteTime" => injury.bite_time = number_arg(args, 0)? as f32,
		"setBurnTime" => injury.burn_time = number_arg(args, 0)? as f32,
		"setStitched" => set_stitched(injury, bool_arg(args, 0)?),
		"setSplint" => set_splint(injury, bool_arg(args, 0)?, number_arg(args, 1)? as f32),
		"setBandaged" => {
			let kind = args.get(3).and_then(Value::as_str).unwrap_or_default();
			set_bandaged(injury, bool_arg(args, 0)?, number_arg(args, 1)? as f32, bool_arg(args, 2)?, kind);
		}
		other => return Err(format!("call `{other}` is not supported on a body part")),
	}
	Ok(Outcome::Nothing)
}

/// A wound made on, or taken off, the part; some also set the bleeding flag.
pub(crate) fn set_wound(
	injury: &mut PartInjury,
	kind: WoundKind,
	on: bool,
	bleeds: bool,
) {
	if on {
		injury.bleeding |= bleeds;
		start_wound(injury, kind);
	} else if kind == WoundKind::Scratch {
		injury.scratch_time = 0.0;
	}
}

fn bool_arg(
	args: &[Value],
	index: usize,
) -> Result<bool, String> {
	args.get(index)
		.and_then(Value::as_bool)
		.ok_or_else(|| format!("argument {index} is not a boolean"))
}

/// Reads the player's flags and the statistics the cases ask for.
pub fn call_injury_player(
	player: &mut ScenarioPlayer,
	function: &str,
	args: &[Value],
) -> Result<Outcome, String> {
	match function {
		"isDead" => Ok(flag(player.dead)),
		"setReduceInfectionPower" => {
			player.body.reduce_infection_power = number_arg(args, 0)? as f32;
			Ok(Outcome::Nothing)
		}
		"getReduceInfectionPower" => Ok(number(f64::from(player.body.reduce_infection_power))),
		other => Err(format!("call `{other}` is not supported")),
	}
}
