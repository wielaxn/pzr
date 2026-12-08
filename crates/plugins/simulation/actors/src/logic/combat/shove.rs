//! The shove and the stomp: what the bare hands reach, when a shove at the floor is a stomp, and the damage number of a stomp (spec
//! `sim/player-combat.md` PA3, PA12, PA13; `sim/weapon-melee.md` WM3, WM7 (e), WM16).
//!
//! A shove and a stomp are made with the bare-hands weapon whatever the hands hold: its script gives the reach, the cone and the push-back. Plain
//! functions over numbers.

use pz_items::weapon::WeaponScript;

use super::config::{CombatConfig, CombatKey};
use super::hit_list::{
	Candidate, Reached, SwingShape, Swinger, is_from_behind, reached_in_order,
};
use super::hit_on_zombie::zombie_faces_attacker;
use super::melee_damage::fatigue_factor;

/// PA13: a shove hits this many characters when a weapon is in the hands and the sandbox option `MultiHitZombies` is on; otherwise, and with the hands empty
/// whatever the option says, one (measured: 10 shoves at three zombies, option off and on, hands empty and the bat in the hands).
const MOST_SHOVE_HITS_MULTI: usize = 3;
const MOST_SHOVE_HITS_SINGLE: usize = 1;
/// WM7 (e): a stomp's number is drawn between these two and rises by `STOMP_PER_STRENGTH_LEVEL` for each Strength level.
const STOMP_LEAST: f32 = 0.7;
const STOMP_MOST: f32 = 1.0;
const STOMP_PER_STRENGTH_LEVEL: f32 = 0.2;
/// WM7 (e): a stomp with no shoes on counts the stomping power as this.
const BAREFOOT_STOMP_POWER: f32 = 0.5;

/// The endurance a shove pays at its collision moment, whatever the hands hold.
// fitted: 0.00259 from 1078 shoves of the stock (weapon-melee "Measured on the stock: the shove ...", run wpn4_shove-20261122T093305Z-40f267: 1.0 minus the
// endurance one update after the collision moment = 0.00259 + 0.00535 x min(D / 0.4, 1), residual sd 0.00011); the formula of PA20 with the bare hands' script
// gives 0.00367 and 0.00571, so the mechanism is not read; all the shoves were used for the fit, none held out.
const SHOVE_SWING_COST: f32 = 0.00259;
/// The endurance the hit of a shove costs when the damage number reaches the bare hands' greatest damage (the same fit); a smaller number pays its share.
const SHOVE_HIT_COST_AT_FULL_SHARE: f32 = 0.00535;

/// PA20 for a shove and a stomp: the cost of the swing at the collision moment.
pub fn shove_swing_cost() -> f32 {
	SHOVE_SWING_COST
}

/// PA20 for a shove and a stomp: the cost of the hit on one character, by the share of the damage number over the bare hands' greatest damage `maximum_damage`.
/// A stomp pays the floor shove multiplier of the configuration (2), and its share counts from twice the greatest damage (measured: the stomp's cost
/// reaches its top at a damage number of 0.8 and is 0.0128 at most).
// fitted: the share for a stomp counts from twice the maximum, from 600 stomps of the stock (the cost table of the spec: 0.0055 below D 0.2 to 0.0126 from D 0.8, plus or
// minus 0.002); all used for the fit.
pub fn shove_hit_cost(
	damage_number: f32,
	maximum_damage: f32,
	stomp: bool,
	config: &CombatConfig,
) -> f32 {
	let multiplier = if stomp {
		config.get_f32(CombatKey::EnduranceLossFloorShoveMultiplier)
	} else {
		1.0
	};
	if maximum_damage <= 0.0 {
		return SHOVE_HIT_COST_AT_FULL_SHARE * multiplier;
	}
	let share = (damage_number / (maximum_damage * multiplier)).clamp(0.0, 1.0);
	SHOVE_HIT_COST_AT_FULL_SHARE * multiplier * share
}

/// PA12, PA13: the shape of a shove: the bare hands' reach and cone, and as many hits as the hands and the option `MultiHitZombies` allow.
pub fn shove_shape(
	bare_hands: &WeaponScript,
	weapon_in_hands: bool,
	multi_hit_zombies: bool,
) -> SwingShape {
	SwingShape {
		reach: bare_hands.max_range,
		min_range: bare_hands.min_range,
		min_angle: bare_hands.min_angle,
		max_angle: bare_hands.max_angle,
		most_hits: if weapon_in_hands && multi_hit_zombies {
			MOST_SHOVE_HITS_MULTI
		} else {
			MOST_SHOVE_HITS_SINGLE
		},
		shoves_inside_min_range: false,
	}
}

/// PA12, PA13: the standing characters a shove reaches, nearest first.
pub fn shoved_targets(
	swinger: &Swinger,
	shape: &SwingShape,
	candidates: &[Candidate],
) -> Vec<Reached> {
	let mut standing = reached_in_order(swinger, shape, candidates, false);
	standing.truncate(shape.most_hits);
	standing
}

/// How a character on the floor lies, seen from the one who stomps: looking at them, with its back turned, or across.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LyingFacing {
	Toward,
	Away,
	Across,
}

/// The bone a stomp touches (WM8): the head takes the damage times three, the spine as it comes, the legs and feet a twentieth.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StompBone {
	Head,
	Spine,
	Legs,
}

/// Where the shove key becomes a stomp, and where the stomp touches which bone, for a character that lies one way (distances between the places of the two
/// characters, in tiles).
#[derive(Debug, Clone, Copy, PartialEq)]
struct StompZone {
	/// The key is a stomp (its animation plays) up to this distance and an ordinary shove beyond.
	stomp_up_to: f64,
	/// The stomp touches a bone up to this distance and nothing beyond.
	touches_up_to: f64,
	/// Up to this distance the stomp touches the first bone; beyond it, the second.
	first_bone_up_to: f64,
	first_bone: StompBone,
	second_bone: StompBone,
}

// pzr:dev D1584 the stomp's zones are fixed distances for three ways of lying; the stock's bone is read from the stomp's capsule, so a crawler that lies at another angle gets the zone of the nearest of the three
// fitted: every limit of the three zones is the middle of the two cells of the stock that bracket it: looking at the player the stomp plays at 1.2 and the key is a
// shove at 1.4 (QUESTIONS weapon.melee.stomp.003: known to 0.2 tiles), the spine is touched at 0.50 and the legs at 0.52, the last touch is at 1.14 and none at 1.16;
// back turned the stomp plays at 1.1 and the key is a shove at 1.2, the head is touched to 1.02 and not at 1.04; across the spine is touched to 0.56, not at 0.58, and
// the key is a shove from 0.6. Run wpn4_stomp_knife-20261122T102222Z-409c8b and wpn4_extra-20261122T110448Z-f377e3 (894 stomps); no limit was held out.
const ZONE_TOWARD: StompZone = StompZone {
	stomp_up_to: 1.3,
	touches_up_to: 1.15,
	first_bone_up_to: 0.51,
	first_bone: StompBone::Spine,
	second_bone: StompBone::Legs,
};
const ZONE_AWAY: StompZone = StompZone {
	stomp_up_to: 1.15,
	touches_up_to: 1.03,
	first_bone_up_to: f64::MAX,
	first_bone: StompBone::Head,
	second_bone: StompBone::Head,
};
const ZONE_ACROSS: StompZone = StompZone {
	stomp_up_to: 0.59,
	touches_up_to: 0.57,
	first_bone_up_to: f64::MAX,
	first_bone: StompBone::Spine,
	second_bone: StompBone::Spine,
};

fn zone_of(facing: LyingFacing) -> StompZone {
	match facing {
		LyingFacing::Toward => ZONE_TOWARD,
		LyingFacing::Away => ZONE_AWAY,
		LyingFacing::Across => ZONE_ACROSS,
	}
}

/// How the candidate lies seen from `swinger`.
pub fn lying_facing(
	swinger: &Swinger,
	candidate: &Candidate,
) -> LyingFacing {
	seen_from((swinger.x, swinger.y), (candidate.x, candidate.y), candidate.facing)
}

/// How a character at `target` that faces `facing` (radians) is seen from `attacker`: with its back turned when the direction from the attacker to it and its facing
/// agree (PA15), looking at the attacker when it faces them (H1), across otherwise.
pub fn seen_from(
	attacker: (f64, f64),
	target: (f64, f64),
	facing: f64,
) -> LyingFacing {
	if is_from_behind(attacker, target, facing) {
		return LyingFacing::Away;
	}
	let to_attacker = (attacker.1 - target.1).atan2(attacker.0 - target.0);
	if zombie_faces_attacker(facing.to_degrees(), to_attacker.to_degrees()) {
		LyingFacing::Toward
	} else {
		LyingFacing::Across
	}
}

/// PA3 2, PA12: the lying character the shove key stomps: no standing target is in reach (the standing one wins, PA10) and the first lying one (PA9) is within the
/// stomp distance of the way it lies.
pub fn stomped_target(
	swinger: &Swinger,
	shape: &SwingShape,
	candidates: &[Candidate],
) -> Option<Reached> {
	if !reached_in_order(swinger, shape, candidates, false).is_empty() {
		return None;
	}
	let first = reached_in_order(swinger, shape, candidates, true)
		.into_iter()
		.next()?;
	let zone = zone_of(lying_facing(swinger, &candidates[first.candidate]));
	(first.distance <= zone.stomp_up_to).then_some(first)
}

/// What a stomp hits: the lying character and the bone the foot touches.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StompStrike {
	pub reached: Reached,
	pub bone: StompBone,
}

/// WM8: the stomp's hit, when the stomp touches a bone of the character [`stomped_target`] names (the stomp plays a little beyond where it touches).
pub fn stomp_strike(
	swinger: &Swinger,
	shape: &SwingShape,
	candidates: &[Candidate],
) -> Option<StompStrike> {
	let reached = stomped_target(swinger, shape, candidates)?;
	let zone = zone_of(lying_facing(swinger, &candidates[reached.candidate]));
	if reached.distance > zone.touches_up_to {
		return None;
	}
	let bone = if reached.distance <= zone.first_bone_up_to {
		zone.first_bone
	} else {
		zone.second_bone
	};
	Some(StompStrike {
		reached,
		bone,
	})
}

/// WM8: what the bone multiplies the stomp's damage number by (the configuration's head and leg keys).
pub fn bone_damage_factor(
	bone: StompBone,
	config: &CombatConfig,
) -> f32 {
	match bone {
		StompBone::Head => config.get_f32(CombatKey::HeadHitDamageSplitModifier),
		StompBone::Spine => 1.0,
		StompBone::Legs => config.get_f32(CombatKey::LegHitDamageSplitModifier),
	}
}

/// PA14, movement-combat C3 (shoved swing): the chance of a shove's or a stomp's critical, which is the knock-down, is this many percent plus 2 for each Strength
/// level, minus 5 for each endurance and heavy-load moodle level and 1.3 for each panic level. Measured: 38, 50 and 53 percent at Strength 0, 5 and 10 against a
/// zombie that looks at the player (1080 shoves; the extra 5 of the default critical does not show in them nor in 600 stomps).
const SHOVE_CRITICAL_BASE: f32 = 35.0;
const SHOVE_CRITICAL_PER_STRENGTH_LEVEL: f32 = 2.0;
const SHOVE_CRITICAL_PER_ENDURANCE_LEVEL: f32 = 5.0;
const SHOVE_CRITICAL_PER_HEAVY_LOAD_LEVEL: f32 = 5.0;
const SHOVE_CRITICAL_PER_PANIC_LEVEL: f32 = 1.3;

/// What the critical chance of a shove or stomp reads.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShoveCriticalInputs {
	pub strength_level: u8,
	pub endurance_level: u8,
	pub heavy_load_level: u8,
	pub panic_level: u8,
	/// The target, in front of the shove or under the stomp, has its back turned and no target of its own, and the hands hold no weapon (the addition of the
	/// configuration's chance from behind; measured with the bat in the hands it is absent).
	pub unaware_target_from_behind_with_empty_hands: bool,
}

/// PA14: the chance, in percent, that a shove or stomp is a critical. A draw of 0 to 99 below it is one.
pub fn shove_critical_chance(
	inputs: &ShoveCriticalInputs,
	config: &CombatConfig,
) -> f32 {
	let mut chance = SHOVE_CRITICAL_BASE
		+ SHOVE_CRITICAL_PER_STRENGTH_LEVEL * f32::from(inputs.strength_level)
		- SHOVE_CRITICAL_PER_ENDURANCE_LEVEL * f32::from(inputs.endurance_level)
		- SHOVE_CRITICAL_PER_HEAVY_LOAD_LEVEL * f32::from(inputs.heavy_load_level)
		- SHOVE_CRITICAL_PER_PANIC_LEVEL * f32::from(inputs.panic_level);
	if inputs.unaware_target_from_behind_with_empty_hands {
		chance += config.get_f32(CombatKey::AdditionalCriticalHitChanceFromBehind);
	}
	chance
}

/// What a stomp's damage number reads.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StompInputs {
	pub strength_level: u8,
	/// The stomping power of the shoes worn, or none with no shoes.
	pub shoe_stomp_power: Option<f32>,
	pub endurance_level: u8,
	pub tired_level: u8,
}

/// WM7 (e), (f): a draw between 0.7 and 1.0 plus 0.2 for each Strength level, times the shoes' stomping power (half with no shoes), times the factors of the
/// endurance and tired moodles. `draw` is in `[0, 1)`.
pub fn stomp_damage_number(
	inputs: &StompInputs,
	draw: f32,
) -> f32 {
	let drawn = STOMP_LEAST + (STOMP_MOST - STOMP_LEAST) * draw;
	let strong = drawn + STOMP_PER_STRENGTH_LEVEL * f32::from(inputs.strength_level);
	strong
		* inputs.shoe_stomp_power.unwrap_or(BAREFOOT_STOMP_POWER)
		* fatigue_factor(inputs.endurance_level)
		* fatigue_factor(inputs.tired_level)
}

#[cfg(test)]
mod tests {
	use pz_items::weapon::{SwingKind, WeaponSkill};

	use super::super::hit_list::TargetPosture;
	use super::*;

	/// The numbers of the install's `Base.BareHands` script that the shove reads.
	fn bare_hands() -> WeaponScript {
		WeaponScript {
			min_damage: 0.2,
			max_damage: 0.4,
			critical_chance: 20.0,
			max_range: 1.1,
			jam_chance: 0.0,
			two_handed: false,
			always_knockdown: false,
			ranged: false,
			skill: WeaponSkill::Blunt,
			swing: SwingKind::Other,
			base_speed: 1.0,
			min_range: 0.0,
			min_angle: 0.5,
			max_angle: 1.0,
			max_hit_count: 3,
			push_back: 0.5,
			critical_multiplier: 2.0,
			endurance_mod: 1.7,
			uses_endurance: true,
			condition_lower_chance_one_in: 10,
			knock_back_on_no_death: true,
			no_maintenance_xp: false,
			script_weight: 1.0,
			door_damage: 1.0,
			tree_damage: 0.0,
			lists_axe: false,
		}
	}

	fn east() -> Swinger {
		Swinger {
			x: 0.0,
			y: 0.0,
			level: 0,
			forward: (1.0, 0.0),
		}
	}

	fn at(x: f64, y: f64, posture: TargetPosture) -> Candidate {
		Candidate {
			x,
			y,
			level: 0,
			posture,
			facing: std::f64::consts::PI,
		}
	}

	// ledger: sim.player.combat.order.001
	// spec player-combat PA13: a shove with a weapon in the hands hits up to three, nearest first, and one with the hands empty hits one.
	#[test]
	fn a_shove_hits_three_with_a_weapon_in_the_hands_and_one_without() {
		let standing = TargetPosture::Standing;
		let candidates = [
			at(1.0, 0.0, standing),
			at(0.4, 0.0, standing),
			at(0.8, 0.0, standing),
			at(0.6, 0.0, standing),
			at(0.5, 3.0, standing),
		];
		let order = |armed| -> Vec<usize> {
			shoved_targets(&east(), &shove_shape(&bare_hands(), armed, true), &candidates)
				.iter()
				.map(|reached| reached.candidate)
				.collect()
		};
		assert_eq!(order(true), vec![1, 3, 2]);
		assert_eq!(order(false), vec![1]);
	}

	// ledger: weapon.melee.reach.001
	// spec weapon-melee "Reach, and which clicks become shoves": the shove key hits from 0.4 to 1.3 tiles and 0 to 40 degrees, not at 1.6 tiles or 80 degrees.
	#[test]
	fn a_shove_reaches_the_stocks_distances_and_angles() {
		let shape = shove_shape(&bare_hands(), true, true);
		let hits = |x: f64, y: f64| {
			!shoved_targets(&east(), &shape, &[at(x, y, TargetPosture::Standing)]).is_empty()
		};
		for distance in [0.4, 0.8, 1.3] {
			assert!(hits(distance, 0.0), "{distance} tiles ahead");
		}
		assert!(!hits(1.6, 0.0));
		let on_ring = |degrees: f64| (0.8 * degrees.to_radians().cos(), 0.8 * degrees.to_radians().sin());
		for degrees in [0.0, 20.0, 40.0] {
			let (x, y) = on_ring(degrees);
			assert!(hits(x, y), "{degrees} degrees");
		}
		let (x, y) = on_ring(80.0);
		assert!(!hits(x, y));
	}

	/// A crawler `distance` tiles east of the swinger that looks along `facing` (radians).
	fn crawler(distance: f64, facing: f64) -> Candidate {
		Candidate {
			facing,
			..at(distance, 0.0, TargetPosture::Crawling)
		}
	}

	const TOWARD: f64 = std::f64::consts::PI;
	const AWAY: f64 = 0.0;
	const ACROSS: f64 = std::f64::consts::FRAC_PI_2;

	// ledger: weapon.melee.stomp.number.001
	// spec weapon-melee "The stomp's reach and the bone it touches", the stock's cells (6 stomps each): a crawler that looks at the player is stomped from the shove key
	// up to 1.2 tiles and shoved plain from 1.4, one with its back turned up to 1.1 and not from 1.2, one across to 0.58 and not from 0.6; a standing zombie in reach
	// comes first.
	#[test]
	fn a_shove_at_a_lying_zombie_is_a_stomp_by_the_way_it_lies_and_nothing_standing_in_reach() {
		let shape = shove_shape(&bare_hands(), false, false);
		let stomps = |distance: f64, facing: f64| stomped_target(&east(), &shape, &[crawler(distance, facing)]).is_some();
		for (distance, facing, expected) in [
			(0.5, TOWARD, true),
			(0.8, TOWARD, true),
			(1.2, TOWARD, true),
			(1.4, TOWARD, false),
			(0.5, AWAY, true),
			(1.1, AWAY, true),
			(1.2, AWAY, false),
			(0.58, ACROSS, true),
			(0.6, ACROSS, false),
		] {
			assert_eq!(stomps(distance, facing), expected, "{distance} tiles, facing {facing}");
		}
		let standing = at(0.9, 0.0, TargetPosture::Standing);
		assert!(stomped_target(&east(), &shape, &[crawler(0.5, TOWARD), standing]).is_none());
	}

	// ledger: weapon.melee.stomp.number.001
	// spec weapon-melee, the stock's edges to 0.02 tiles: looking at the player the spine is touched to 0.50, the legs from 0.52 to 1.14 and nothing from 1.16; with its
	// back turned the head to 1.02 and nothing from 1.04; across the spine to 0.56 and nothing from 0.58.
	#[test]
	fn a_stomp_touches_the_spine_the_legs_or_the_head_by_the_way_the_crawler_lies_and_how_far_it_is() {
		let shape = shove_shape(&bare_hands(), false, false);
		let bone = |distance: f64, facing: f64| {
			stomp_strike(&east(), &shape, &[crawler(distance, facing)]).map(|strike| strike.bone)
		};
		for (distance, expected) in [
			(0.3, Some(StompBone::Spine)),
			(0.5, Some(StompBone::Spine)),
			(0.52, Some(StompBone::Legs)),
			(1.14, Some(StompBone::Legs)),
			(1.16, None),
			(1.2, None),
		] {
			assert_eq!(bone(distance, TOWARD), expected, "looking at the player, {distance} tiles");
		}
		for (distance, expected) in [(0.3, Some(StompBone::Head)), (1.02, Some(StompBone::Head)), (1.04, None)] {
			assert_eq!(bone(distance, AWAY), expected, "back turned, {distance} tiles");
		}
		for (distance, expected) in [(0.3, Some(StompBone::Spine)), (0.56, Some(StompBone::Spine)), (0.58, None)] {
			assert_eq!(bone(distance, ACROSS), expected, "across, {distance} tiles");
		}
	}

	// ledger: weapon.melee.stomp.number.001
	// spec weapon-melee WM8: the head takes three times the number, the legs a twentieth, the spine as it comes.
	#[test]
	fn the_bone_multiplies_the_number_by_the_configurations_head_and_leg_keys() {
		let config = CombatConfig::new();
		assert_eq!(bone_damage_factor(StompBone::Head, &config), 3.0);
		assert_eq!(bone_damage_factor(StompBone::Spine, &config), 1.0);
		assert_eq!(bone_damage_factor(StompBone::Legs, &config), 0.05);
	}

	fn calm() -> ShoveCriticalInputs {
		ShoveCriticalInputs {
			strength_level: 0,
			endurance_level: 0,
			heavy_load_level: 0,
			panic_level: 0,
			unaware_target_from_behind_with_empty_hands: false,
		}
	}

	// ledger: weapon.melee.shove.knockdown.001
	// spec weapon-melee, 1080 shoves: the knock-down is the critical roll, 35 + 2 Strength percent (38, 50 and 53 measured at Strength 0, 5 and 10), plus 30 behind a
	// zombie with no target with the hands empty (67.5, 82.5 and 80 measured), less 5 for each endurance and heavy-load level and 1.3 for each panic level.
	#[test]
	fn the_shoves_critical_chance_is_35_plus_two_a_strength_level_and_thirty_more_from_behind_with_empty_hands() {
		let config = CombatConfig::new();
		let chance = |inputs: ShoveCriticalInputs| shove_critical_chance(&inputs, &config);
		for (strength, expected) in [(0, 35.0), (5, 45.0), (10, 55.0)] {
			assert_eq!(chance(ShoveCriticalInputs { strength_level: strength, ..calm() }), expected);
			let behind = ShoveCriticalInputs {
				strength_level: strength,
				unaware_target_from_behind_with_empty_hands: true,
				..calm()
			};
			assert_eq!(chance(behind), expected + 30.0);
		}
		let tired = ShoveCriticalInputs {
			endurance_level: 1,
			heavy_load_level: 1,
			panic_level: 2,
			..calm()
		};
		assert!((chance(tired) - (35.0 - 5.0 - 5.0 - 2.6)).abs() < 1e-4);
	}

	// ledger: weapon.melee.shove.endurance.001
	// spec weapon-melee, 1078 shoves: 1.0 minus the endurance one update after the collision moment is 0.00259 + 0.00535 x min(D / 0.4, 1); a stomp pays the hit twice and
	// its share counts from twice the greatest damage (0.0055 below D 0.2, 0.0097 at 0.5 to 0.6, 0.0126 from 0.8, plus or minus 0.002).
	#[test]
	fn a_shove_pays_the_swing_and_the_share_of_the_hit_the_damage_number_takes() {
		let config = CombatConfig::new();
		let shove = |damage: f32| shove_swing_cost() + shove_hit_cost(damage, 0.4, false, &config);
		assert!((shove(0.2) - (0.00259 + 0.00535 * 0.5)).abs() < 1e-6);
		assert!((shove(0.4) - 0.00794).abs() < 1e-6);
		assert!((shove(0.9) - 0.00794).abs() < 1e-6, "the share stops at 1");
		let stomp = |damage: f32| shove_swing_cost() + shove_hit_cost(damage, 0.4, true, &config);
		for (damage, measured) in [(0.15, 0.0055), (0.55, 0.0097), (0.9, 0.0126), (3.0, 0.0128)] {
			assert!((stomp(damage) - measured).abs() < 0.002, "D {damage}: {} against {measured}", stomp(damage));
		}
		assert!(stomp(3.0) <= 0.0134);
	}

	// ledger: weapon.melee.shove.hits.001
	// spec weapon-melee, "hits per shove": with the sandbox option MultiHitZombies off a shove hits one zombie, with the hands empty or a weapon in them; with it on, three
	// with a weapon in the hands and one with the hands empty.
	#[test]
	fn a_shove_hits_one_zombie_unless_the_option_lets_a_weapon_in_the_hands_hit_three() {
		let shape = |armed, multi| shove_shape(&bare_hands(), armed, multi).most_hits;
		assert_eq!(
			[shape(false, false), shape(true, false), shape(false, true), shape(true, true)],
			[1, 1, 1, 3]
		);
	}

	// ledger: sim.combat.shove.001
	// spec weapon-melee WM7 (e): the stomp's number is a draw between 0.7 and 1.0 plus 0.2 a Strength level, times the shoes' stomping power, half with no shoes.
	#[test]
	fn the_stomp_number_is_the_draw_plus_strength_times_the_shoes() {
		let shod = StompInputs {
			strength_level: 5,
			shoe_stomp_power: Some(2.0),
			endurance_level: 0,
			tired_level: 0,
		};
		assert!((stomp_damage_number(&shod, 0.0) - (0.7 + 1.0) * 2.0).abs() < 1e-6);
		assert!((stomp_damage_number(&shod, 1.0) - (1.0 + 1.0) * 2.0).abs() < 1e-6);
		let barefoot = StompInputs {
			shoe_stomp_power: None,
			strength_level: 0,
			..shod
		};
		assert!((stomp_damage_number(&barefoot, 0.5) - 0.85 * 0.5).abs() < 1e-6);
	}

	// spec weapon-melee WM7 (f): the endurance and tired moodle levels multiply the number by 1, 0.5, 0.2, 0.1 and 0.05.
	#[test]
	fn the_moodles_of_endurance_and_tiredness_weaken_a_stomp() {
		let tired = StompInputs {
			strength_level: 0,
			shoe_stomp_power: Some(1.0),
			endurance_level: 1,
			tired_level: 2,
		};
		assert!((stomp_damage_number(&tired, 0.0) - 0.7 * 0.5 * 0.2).abs() < 1e-6);
	}
}
