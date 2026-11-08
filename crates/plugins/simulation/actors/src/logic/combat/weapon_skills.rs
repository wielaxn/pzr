//! Which character skill a weapon uses and the weapon level it reads (spec movement-combat C2 item 2, C3).

use pz_items::weapon::WeaponSkill;

use crate::logic::perks::Perk;

/// C3: the character skill a weapon category uses.
pub fn perk_of_weapon_skill(skill: WeaponSkill) -> Perk {
	match skill {
		WeaponSkill::Axe => Perk::Axe,
		WeaponSkill::Blunt => Perk::Blunt,
		WeaponSkill::SmallBlunt => Perk::SmallBlunt,
		WeaponSkill::LongBlade => Perk::LongBlade,
		WeaponSkill::SmallBlade => Perk::SmallBlade,
		WeaponSkill::Spear => Perk::Spear,
	}
}

/// C2 item 2: the weapon level is one below the skill level, and never below 0.
const WEAPON_LEVEL_BELOW_SKILL: u8 = 1;

/// The weapon level a character reads for a weapon (`getWeaponLevel`).
///
/// Open item (spec/QUESTIONS.md, `sim.combat.melee.003`): the spec says "skill minus 1" for every weapon, but the
/// 12 axe cases of `combat/crit` read the skill level itself (3 at skill 3, 10 at skill 10) while the 56 other weapon
/// cases read skill minus 1. The oracle's reads win, so an axe is the one weapon with no reduction.
pub fn weapon_level(
	skill: WeaponSkill,
	skill_level: u8,
) -> u8 {
	match skill {
		WeaponSkill::Axe => skill_level,
		_ => skill_level.saturating_sub(WEAPON_LEVEL_BELOW_SKILL),
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	// Expected values are the oracle reads of combat/crit: bat at skill 0, 1, 3, 10 reads 0, 0, 2, 9; axe 0, 1, 3, 10.
	#[test]
	fn a_weapon_reads_one_level_below_the_skill_and_an_axe_reads_the_skill() {
		let bat: Vec<u8> =
			[0, 1, 3, 10].map(|skill| weapon_level(WeaponSkill::Blunt, skill)).to_vec();
		assert_eq!(bat, [0, 0, 2, 9]);
		let axe: Vec<u8> =
			[0, 1, 3, 10].map(|skill| weapon_level(WeaponSkill::Axe, skill)).to_vec();
		assert_eq!(axe, [0, 1, 3, 10]);
	}
}
