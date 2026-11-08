//! The critical chance of a swing or shot (spec movement-combat C3, F3), an integer percent.

use super::config::{CombatConfig, CombatKey};

/// C3: a two-handed weapon held in one hand loses a third of its chance.
const TWO_HANDED_ONE_HAND_DIVISOR: f32 = 3.0;
/// C3: a fresh swing (charge below 2) loses a fifth.
const FRESH_SWING_DIVISOR: f32 = 5.0;
/// C3: percent gained for each level of the weapon's skill.
const PER_SKILL_LEVEL: f32 = 3.0;
/// C3: percent lost for each endurance moodle level.
const PER_ENDURANCE_LEVEL: f32 = 5.0;
/// C3: percent lost for each heavy-load moodle level.
const PER_HEAVY_LOAD_LEVEL: f32 = 5.0;
/// C3: percent lost for each panic moodle level.
const PER_PANIC_LEVEL: f32 = 1.3;
/// C3: the chance is limited to this range before it is cut to a whole number.
const LOWEST_CHANCE: f32 = 10.0;
const HIGHEST_CHANCE: f32 = 90.0;
/// C3: an always-knockdown weapon (the sledgehammer) reads this.
const ALWAYS_KNOCKDOWN_CHANCE: i32 = 100;
/// C3: percent a zombie's toughness setting moves the chance.
const TOUGHNESS_STEP: f32 = 6.0;

/// The sandbox `ZombieLore.Toughness` value: 1 lowers the chance by 6, 3 raises it by 6, 2 and 4 leave it (C3, measured
/// at 1 to 4). The stock default is 4 (`spec/data/sandbox-options.tsv`), which leaves the chance as it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZombieToughness(pub u8);

impl ZombieToughness {
	/// The stock setting.
	pub const STOCK: ZombieToughness = ZombieToughness(4);

	fn chance_shift(self) -> f32 {
		match self.0 {
			1 => -TOUGHNESS_STEP,
			3 => TOUGHNESS_STEP,
			_ => 0.0,
		}
	}
}

/// What the critical chance of a melee swing reads (C3).
#[derive(Debug, Clone, Copy)]
pub struct MeleeCritInputs {
	/// The weapon script's `CriticalChance`.
	pub script_chance: f32,
	pub two_handed: bool,
	/// Whether the weapon is held in both hands.
	pub held_in_both_hands: bool,
	pub always_knockdown: bool,
	/// The level of the skill of the weapon's category.
	pub skill_level: u8,
	pub endurance_level: u8,
	pub heavy_load_level: u8,
	pub panic_level: u8,
	pub toughness: ZombieToughness,
}

/// C3: the critical chance of a fresh melee swing against a zombie.
pub fn melee_critical_chance(inputs: &MeleeCritInputs) -> i32 {
	if inputs.always_knockdown {
		return ALWAYS_KNOCKDOWN_CHANCE;
	}
	let mut chance = inputs.script_chance;
	if inputs.two_handed && !inputs.held_in_both_hands {
		chance -= chance / TWO_HANDED_ONE_HAND_DIVISOR;
	}
	chance -= chance / FRESH_SWING_DIVISOR;
	chance += PER_SKILL_LEVEL * f32::from(inputs.skill_level);
	chance -= PER_ENDURANCE_LEVEL * f32::from(inputs.endurance_level)
		+ PER_HEAVY_LOAD_LEVEL * f32::from(inputs.heavy_load_level)
		+ PER_PANIC_LEVEL * f32::from(inputs.panic_level);
	chance += inputs.toughness.chance_shift();
	chance.clamp(LOWEST_CHANCE, HIGHEST_CHANCE) as i32
}

/// The critical chance of a ranged weapon aimed at a target `distance` tiles away.
///
/// Open item (spec/QUESTIONS.md, `sim.combat.crit.002`): only the point-blank case was measured (F3: a pistol with
/// script chance 20 reads 60, 30 and 20 with the point-blank bonus at 40, 10 and 0, standing on the target). The
/// chance there is the script chance plus the bonus. Away from the target the bonus is taken to fall off the way the
/// hit chance's point-blank term does (F2): linearly to nothing at the point-blank distance. Nothing else of the
/// ranged chain (aiming skill, moodles) is specified, so nothing else is applied.
pub fn ranged_critical_chance(
	script_chance: f32,
	distance: f32,
	config: &CombatConfig,
) -> i32 {
	let reach = config.get_f32(CombatKey::PointBlankDistance);
	let bonus = config.get_f32(CombatKey::PointBlankToHitMaximumBonus);
	let share = if reach > 0.0 {
		((reach - distance) / reach).clamp(0.0, 1.0)
	} else {
		0.0
	};
	(script_chance + bonus * share) as i32
}

#[cfg(test)]
mod tests {
	use super::*;

	fn swing(
		script_chance: f32,
		skill_level: u8,
	) -> MeleeCritInputs {
		MeleeCritInputs {
			script_chance,
			two_handed: true,
			held_in_both_hands: false,
			always_knockdown: false,
			skill_level,
			endurance_level: 0,
			heavy_load_level: 0,
			panic_level: 0,
			toughness: ZombieToughness::STOCK,
		}
	}

	// Expected values are oracle reads of combat/crit (bat 21 at skill 0 and 51 at skill 10; axe 10 and 40).
	#[test]
	fn a_bat_swung_with_one_hand_reads_21_at_skill_0_and_51_at_skill_10() {
		assert_eq!(melee_critical_chance(&swing(40.0, 0)), 21);
		assert_eq!(melee_critical_chance(&swing(40.0, 10)), 51);
	}

	#[test]
	fn the_chance_is_never_below_10_percent() {
		assert_eq!(melee_critical_chance(&swing(20.0, 0)), 10);
	}

	#[test]
	fn holding_a_two_handed_weapon_in_both_hands_raises_the_chance() {
		let both = MeleeCritInputs {
			held_in_both_hands: true,
			..swing(20.0, 4)
		};
		assert_eq!(melee_critical_chance(&both), 28);
		assert_eq!(melee_critical_chance(&swing(20.0, 4)), 22);
	}

	#[test]
	fn an_always_knockdown_weapon_reads_100() {
		let hammer = MeleeCritInputs {
			always_knockdown: true,
			..swing(20.0, 0)
		};
		assert_eq!(melee_critical_chance(&hammer), 100);
	}

	#[test]
	fn weak_zombies_raise_the_chance_and_tough_ones_lower_it() {
		let at = |toughness| MeleeCritInputs {
			toughness: ZombieToughness(toughness),
			..swing(20.0, 5)
		};
		let chances: Vec<i32> =
			[1, 2, 3, 4].map(|toughness| melee_critical_chance(&at(toughness))).to_vec();
		assert_eq!(chances, [19, 25, 31, 25]);
	}

	#[test]
	fn endurance_load_and_panic_levels_lower_the_chance() {
		let tired = MeleeCritInputs {
			endurance_level: 3,
			..swing(40.0, 2)
		};
		assert_eq!(melee_critical_chance(&tired), 12);
		let panicking = MeleeCritInputs {
			panic_level: 4,
			..swing(40.0, 2)
		};
		assert_eq!(melee_critical_chance(&panicking), 22);
	}

	// F3: the pistol's reads 60, 30 and 20 at bonus 40, 10 and 0, on top of the target.
	#[test]
	fn a_pistol_on_its_target_adds_the_point_blank_bonus_and_follows_the_live_setting() {
		let mut config = CombatConfig::new();
		assert_eq!(ranged_critical_chance(20.0, 0.0, &config), 60);
		config.set(CombatKey::PointBlankToHitMaximumBonus, 10.0);
		assert_eq!(ranged_critical_chance(20.0, 0.0, &config), 30);
		config.set(CombatKey::PointBlankToHitMaximumBonus, 0.0);
		assert_eq!(ranged_critical_chance(20.0, 0.0, &config), 20);
	}
}
