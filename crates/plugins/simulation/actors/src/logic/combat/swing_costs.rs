//! What a melee swing costs the swinger in endurance: once at the collision moment even when nothing is hit, and once for each character hit (spec
//! `sim/player-combat.md` PA20; `sim/weapon-melee.md` WM15; `sim/movement-combat.md` E4). The numbers of the configuration are read from it as the
//! rules run.

use super::config::{CombatConfig, CombatKey};

/// PA20 (1): the swing's own cost reads this where the hit's reads `ENDURANCE_LOSS_BASE_SCALE`.
const SWING_BASE_SCALE: f32 = 0.18;
/// A swing's cost for an asthmatic character is multiplied by this (trait-effects TR4.2).
const ASTHMATIC_FACTOR: f32 = 1.2;

/// What the costs of a swing read.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CostInputs {
	/// The weapon's effective weight.
	pub weight: f32,
	/// The weapon's fatigue modifier for this character (WI7).
	pub weapon_fatigue: f32,
	/// The character's own fatigue modifier.
	pub character_fatigue: f32,
	/// The weapon's `EnduranceMod`.
	pub endurance_mod: f32,
	/// A two-handed weapon that is not held in both hands adds a penalty.
	pub two_handed_in_one_hand: bool,
	pub asthmatic: bool,
}

/// How the hit that is paid for went.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HitShare {
	/// The hit did no damage.
	NoDamage,
	/// A close kill with a knife.
	CloseKill,
	/// The damage applied and the weapon's greatest damage: the cost is the smaller of their ratio and 1.
	Damage { applied: f32, weapon_maximum: f32 },
}

/// PA20 (1): `(w x 0.18 x wf x pf x we x 0.3 + t) x 0.04 x k`, paid once at the collision moment.
pub fn swing_cost(inputs: &CostInputs, config: &CombatConfig) -> f32 {
	let weighed = inputs.weight
		* SWING_BASE_SCALE
		* inputs.weapon_fatigue
		* inputs.character_fatigue
		* inputs.endurance_mod
		* config.get_f32(CombatKey::EnduranceLossWeightModifier);
	let cost = (weighed + two_hand_penalty(inputs, config))
		* config.get_f32(CombatKey::EnduranceLossFinalMultiplier);
	if inputs.asthmatic {
		cost * ASTHMATIC_FACTOR
	} else {
		cost
	}
}

/// PA20 (2): `(w x BASE_SCALE x wf x pf x we x WEIGHT_MODIFIER + t2) x FINAL x d`, paid for each character hit.
pub fn hit_cost(inputs: &CostInputs, share: HitShare, config: &CombatConfig) -> f32 {
	let weighed = inputs.weight
		* config.get_f32(CombatKey::EnduranceLossBaseScale)
		* inputs.weapon_fatigue
		* inputs.character_fatigue
		* inputs.endurance_mod
		* config.get_f32(CombatKey::EnduranceLossWeightModifier);
	let cost = (weighed + two_hand_penalty(inputs, config))
		* config.get_f32(CombatKey::EnduranceLossFinalMultiplier);
	let cost = if inputs.asthmatic {
		cost * ASTHMATIC_FACTOR
	} else {
		cost
	};
	cost * damage_share(share, config)
}

/// The penalty of a two-handed weapon held in one hand: the weight over the divisor over the scale.
fn two_hand_penalty(inputs: &CostInputs, config: &CombatConfig) -> f32 {
	if !inputs.two_handed_in_one_hand {
		return 0.0;
	}
	inputs.weight
		/ config.get_f32(CombatKey::EnduranceLossTwoHandedPenaltyDivisor)
		/ config.get_f32(CombatKey::EnduranceLossTwoHandedPenaltyScale)
}

fn damage_share(share: HitShare, config: &CombatConfig) -> f32 {
	match share {
		HitShare::NoDamage => 1.0,
		HitShare::CloseKill => config.get_f32(CombatKey::EnduranceLossCloseKillModifier),
		HitShare::Damage {
			applied,
			weapon_maximum,
		} if weapon_maximum > 0.0 => (applied / weapon_maximum).min(1.0),
		HitShare::Damage { .. } => 1.0,
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	/// A baseball bat (weight 2, endurance modifier 1) in both hands, no perk bonus, no trait.
	fn bat() -> CostInputs {
		CostInputs {
			weight: 2.0,
			weapon_fatigue: 1.0,
			character_fatigue: 1.0,
			endurance_mod: 1.0,
			two_handed_in_one_hand: false,
			asthmatic: false,
		}
	}

	fn near(got: f32, expected: f32) {
		assert!((got - expected).abs() < 1e-6, "{got} against {expected}");
	}

	// PA20 (1): (2 x 0.18 x 0.3) x 0.04 = 0.00432.
	#[test]
	fn a_swing_costs_by_the_weight_of_the_weapon() {
		near(swing_cost(&bat(), &CombatConfig::new()), 0.00432);
		let sledgehammer = CostInputs {
			weight: 6.0,
			endurance_mod: 4.0,
			..bat()
		};
		near(
			swing_cost(&sledgehammer, &CombatConfig::new()),
			6.0 * 0.18 * 4.0 * 0.3 * 0.04,
		);
	}

	// PA20: a two-handed weapon in one hand adds w / 1.5 / 10; the asthmatic pays 1.2 times; a perk of level 8 or more lowers the weight term.
	#[test]
	fn a_one_handed_bat_an_asthmatic_and_a_skilled_swinger_cost_differently() {
		let config = CombatConfig::new();
		let one_hand = CostInputs {
			two_handed_in_one_hand: true,
			..bat()
		};
		near(
			swing_cost(&one_hand, &config),
			(2.0 * 0.18 * 0.3 + 2.0 / 1.5 / 10.0) * 0.04,
		);
		let asthmatic = CostInputs {
			asthmatic: true,
			..bat()
		};
		near(swing_cost(&asthmatic, &config), 0.00432 * 1.2);
		let skilled = CostInputs {
			weapon_fatigue: 0.8,
			..bat()
		};
		near(swing_cost(&skilled, &config), 0.00432 * 0.8);
	}

	// PA20 (2): the hit costs with the base scale 0.28 times the share the damage took of the weapon's greatest; no damage costs all of it; a close kill a fifth.
	#[test]
	fn a_hit_costs_by_the_share_of_the_damage() {
		let config = CombatConfig::new();
		let full = 2.0 * 0.28 * 0.3 * 0.04;
		let hit = |share| hit_cost(&bat(), share, &config);
		near(hit(HitShare::NoDamage), full);
		near(
			hit(HitShare::Damage {
				applied: 0.55,
				weapon_maximum: 1.1,
			}),
			full * 0.5,
		);
		near(
			hit(HitShare::Damage {
				applied: 3.0,
				weapon_maximum: 1.1,
			}),
			full,
		);
		near(hit(HitShare::CloseKill), full * 0.2);
	}

	// The configuration is read as the rules run (movement-combat C1): a mod that sets a key changes the next swing.
	#[test]
	fn the_configuration_is_read_live() {
		let mut config = CombatConfig::new();
		config.set(CombatKey::EnduranceLossFinalMultiplier, 0.08);
		near(swing_cost(&bat(), &config), 0.00864);
	}
}
