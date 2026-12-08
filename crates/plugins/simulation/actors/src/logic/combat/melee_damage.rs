//! The damage a melee hit relays against a zombie, as the server rolls it (spec movement-combat C2, C2b).
//!
//! The chain is the spec's, step by step. **Open item** (spec/QUESTIONS.md, `sim.combat.melee.002`): the oracle's
//! measured mean damage is 1.06 to 1.28 times what this chain gives (levels 6 to 28 percent higher) and its spread is
//! wider (standard deviation 0.31 against 0.16 predicted for the bat). The chain is kept as specified; no factor is
//! added to close the gap. Not applied yet, for lack of a precise rule: the panic and stress subtraction and the arm
//! pain division (C2 item 5, "source only" and ambiguous about the level it counts from).

use pz_items::weapon::WeaponScript;

use super::config::{CombatConfig, CombatKey};

/// C2: the factor on the first hit of a swing.
const FIRST_HIT_FACTOR: f32 = 2.0;
/// C2 item 3: the Strength multiplier is 0.75 at Strength 0 and rises by 0.05 a level.
const STRENGTH_FACTOR_AT_ZERO: f32 = 0.75;
const STRENGTH_FACTOR_PER_LEVEL: f32 = 0.05;
/// C2 item 2: the damage modifier of the weapon skill: 1.1 from skill 3, 1.2 from skill 7 (below 3 it is 1: source only).
const SKILL_BONUS_FROM_LEVEL: u8 = 3;
const SKILL_BONUS: f32 = 1.1;
const HIGH_SKILL_BONUS_FROM_LEVEL: u8 = 7;
const HIGH_SKILL_BONUS: f32 = 1.2;
/// C2 item 4: the distance factor is twice the distance over the reach, and 1 when that is below 0.3.
const DISTANCE_FACTOR_SCALE: f32 = 2.0;
const DISTANCE_FACTOR_FLOOR: f32 = 0.3;
/// C2 item 5: the multiplier of the attacker's endurance and tired moodle levels 0 to 4.
const FATIGUE_MOODLE_FACTORS: [f32; 5] = [1.0, 0.5, 0.2, 0.1, 0.05];
/// C2b: a zombie's health falls by this much for each point of relayed damage.
const ZOMBIE_HEALTH_LOSS_PER_DAMAGE: f32 = 0.15;
/// C2 item 6: a defense percentage reduces the damage to `|1 - defense / 100|` of it.
const PERCENT: f32 = 100.0;

/// Which part of the zombie the report says was hit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HitPlace {
	Body,
	Head,
	Leg,
}

/// What one hit's damage reads.
#[derive(Debug, Clone, Copy)]
pub struct MeleeHit {
	pub weapon: WeaponScript,
	/// A uniform draw in `[0, 1)` that picks the damage inside the weapon's range.
	pub draw: f32,
	/// The weapon level the attacker reads (`getWeaponLevel`).
	pub weapon_level: u8,
	/// The level of the skill of the weapon's category.
	pub skill_level: u8,
	pub strength_level: u8,
	pub distance_tiles: f32,
	pub endurance_level: u8,
	pub tired_level: u8,
	pub place: HitPlace,
	/// The worn-item defense percentage at the place that was hit (0 for a zombie that wears nothing).
	pub defense_percent: f32,
	/// A two-handed weapon swung with one hand.
	pub two_handed_in_one_hand: bool,
}

/// C2 item 3: the Strength multiplier.
fn strength_factor(strength_level: u8) -> f32 {
	STRENGTH_FACTOR_AT_ZERO + STRENGTH_FACTOR_PER_LEVEL * f32::from(strength_level)
}

/// C2 item 2: the damage modifier of the weapon skill level.
fn skill_damage_factor(skill_level: u8) -> f32 {
	if skill_level >= HIGH_SKILL_BONUS_FROM_LEVEL {
		HIGH_SKILL_BONUS
	} else if skill_level >= SKILL_BONUS_FROM_LEVEL {
		SKILL_BONUS
	} else {
		1.0
	}
}

/// C2 item 4: closer hits do the base damage, far ones (up to the reach) up to twice.
pub fn distance_factor(
	distance: f32,
	reach: f32,
) -> f32 {
	let factor = DISTANCE_FACTOR_SCALE * distance / reach;
	if factor < DISTANCE_FACTOR_FLOOR {
		1.0
	} else {
		factor
	}
}

/// C2 item 5: the multiplier of an endurance or tired moodle level.
pub fn fatigue_factor(level: u8) -> f32 {
	let last = FATIGUE_MOODLE_FACTORS.len() - 1;
	FATIGUE_MOODLE_FACTORS[usize::from(level).min(last)]
}

/// C2 item 1: a point in the weapon's damage range.
fn weapon_roll(
	weapon: &WeaponScript,
	draw: f32,
) -> f32 {
	weapon.min_damage + (weapon.max_damage - weapon.min_damage) * draw
}

/// C2: the damage a hit relays, reading the live configuration for the weapon-level and received-damage numbers.
pub fn relayed_melee_damage(
	hit: &MeleeHit,
	config: &CombatConfig,
) -> f32 {
	let base = config.get_f32(CombatKey::BaseWeaponDamageMultiplier);
	let per_level = config.get_f32(CombatKey::WeaponLevelDamageMultiplierIncrement);
	let weapon_level_factor = base + per_level * f32::from(hit.weapon_level);
	let mut damage = weapon_roll(&hit.weapon, hit.draw)
		* skill_damage_factor(hit.skill_level)
		* strength_factor(hit.strength_level)
		* FIRST_HIT_FACTOR
		* weapon_level_factor
		* config.get_f32(CombatKey::NonPlayerReceivedDamageMultiplier)
		* distance_factor(hit.distance_tiles, hit.weapon.max_range);
	damage *= fatigue_factor(hit.endurance_level) * fatigue_factor(hit.tired_level);
	damage *= (1.0 - hit.defense_percent / PERCENT).abs();
	damage *= place_factor(hit.place, config);
	if hit.two_handed_in_one_hand {
		damage *= config.get_f32(CombatKey::DamagePenaltyOneHandedTwoHandedWeaponMultiplier);
	}
	damage
}

/// C2 item 7: a head hit multiplies and a leg hit divides, both set in the configuration.
fn place_factor(
	place: HitPlace,
	config: &CombatConfig,
) -> f32 {
	match place {
		HitPlace::Body => 1.0,
		HitPlace::Head => config.get_f32(CombatKey::HeadHitDamageSplitModifier),
		HitPlace::Leg => config.get_f32(CombatKey::LegHitDamageSplitModifier),
	}
}

/// C2b: how much of a zombie's health a relayed damage takes.
pub fn zombie_health_loss(relayed_damage: f32) -> f32 {
	relayed_damage * ZOMBIE_HEALTH_LOSS_PER_DAMAGE
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_items::weapon::{SwingKind, WeaponSkill};

	fn bat() -> WeaponScript {
		WeaponScript {
			min_damage: 0.8,
			max_damage: 1.1,
			critical_chance: 40.0,
			max_range: 1.25,
			jam_chance: 0.0,
			two_handed: true,
			always_knockdown: false,
			ranged: false,
			skill: WeaponSkill::Blunt,
			swing: SwingKind::Other,
			base_speed: 1.0,
			min_range: 0.61,
			min_angle: 0.75,
			max_angle: 1.0,
			max_hit_count: 2,
			push_back: 0.5,
			critical_multiplier: 2.0,
			endurance_mod: 1.0,
			uses_endurance: true,
			condition_lower_chance_one_in: 20,
			knock_back_on_no_death: true,
			no_maintenance_xp: false,
			script_weight: 2.0,
			door_damage: 1.0,
			tree_damage: 0.0,
			lists_axe: false,
		}
	}

	fn bare_hit() -> MeleeHit {
		MeleeHit {
			weapon: bat(),
			draw: 0.5,
			weapon_level: 0,
			skill_level: 0,
			strength_level: 5,
			distance_tiles: 0.0,
			endurance_level: 0,
			tired_level: 0,
			place: HitPlace::Body,
			defense_percent: 0.0,
			two_handed_in_one_hand: false,
		}
	}

	// Spec C2: the chain for the bat at skill 0 and Strength 5 predicts a mean of 0.855 (0.95 * 2 * 0.3 * 1.5), with the
	// distance factor 1 below 0.3 of the reach.
	#[test]
	fn the_chain_for_a_bat_at_skill_zero_gives_the_specs_predicted_mean() {
		let damage = relayed_melee_damage(&bare_hit(), &CombatConfig::new());
		assert!((damage - 0.855).abs() < 1e-4, "{damage}");
	}

	#[test]
	fn endurance_levels_scale_the_damage_by_the_measured_ratios() {
		let config = CombatConfig::new();
		let full = relayed_melee_damage(&bare_hit(), &config);
		let at_level = |endurance_level| {
			relayed_melee_damage(
				&MeleeHit {
					endurance_level,
					..bare_hit()
				},
				&config,
			) / full
		};
		let ratios: Vec<f32> = [1, 2, 3, 4].map(at_level).to_vec();
		for (ratio, expected) in ratios.iter().zip([0.5, 0.2, 0.1, 0.05]) {
			assert!((ratio - expected).abs() < 1e-5);
		}
	}

	#[test]
	fn a_retuned_configuration_changes_the_next_hit() {
		let mut config = CombatConfig::new();
		let before = relayed_melee_damage(&bare_hit(), &config);
		config.set(CombatKey::NonPlayerReceivedDamageMultiplier, 3.0);
		let after = relayed_melee_damage(&bare_hit(), &config);
		assert!((after / before - 2.0).abs() < 1e-5);
	}

	#[test]
	fn a_head_hit_triples_and_a_two_handed_weapon_in_one_hand_halves() {
		let config = CombatConfig::new();
		let body = relayed_melee_damage(&bare_hit(), &config);
		let head = MeleeHit {
			place: HitPlace::Head,
			..bare_hit()
		};
		assert!((relayed_melee_damage(&head, &config) / body - 3.0).abs() < 1e-5);
		let one_hand = MeleeHit {
			two_handed_in_one_hand: true,
			..bare_hit()
		};
		assert!((relayed_melee_damage(&one_hand, &config) / body - 0.5).abs() < 1e-5);
	}

	#[test]
	fn a_zombie_loses_015_of_its_health_for_each_point_of_damage() {
		assert!((zombie_health_loss(2.0) - 0.3).abs() < 1e-6);
	}
}
