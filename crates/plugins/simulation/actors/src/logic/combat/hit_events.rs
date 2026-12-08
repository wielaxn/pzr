//! The numbers behind the Lua events of a melee hit: the body part the hit event names and the damage the character-hit event carries (spec
//! `sim/weapon-melee.md` WM18).

use super::hit_on_zombie::ZombieHitPart;

/// spec: weapon.melee.hitpart.001: the head takes one hit in this many in place of a torso part.
const HEAD_ONE_IN: f64 = 7.0;
/// spec: weapon.melee.hitpart.001: a critical swing gets a second chance of one in this many at the head.
const CRITICAL_HEAD_ONE_IN: f64 = 3.0;
/// spec: weapon.melee.events.001: a zombie hit this many times or more has its next hit's damage inflated.
const INFLATION_FROM_HIT_COUNT: u32 = 4;
/// spec: weapon.melee.events.001: the inflation is the hit counter less this, times [`INFLATION_PER_HIT`].
const INFLATION_COUNTER_OFFSET: f32 = 2.0;
const INFLATION_PER_HIT: f32 = 1.5;

/// The three draws that choose the part a hit event names, each in `[0, 1)`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HitPartDraws {
	pub torso: f64,
	pub head: f64,
	pub critical_head: f64,
}

/// WM18: the part `OnHitZombie` names. The upper or the lower torso with equal chance, the head one time in 7 in place of the torso part, and a critical
/// swing a second chance of one in 3 at the head: a plain swing gives 3/7, 3/7 and 1/7 (upper, lower, head), a critical one 2/7, 2/7 and 3/7.
pub fn hit_event_part(
	critical: bool,
	draws: HitPartDraws,
) -> ZombieHitPart {
	let head = draws.head < 1.0 / HEAD_ONE_IN
		|| (critical && draws.critical_head < 1.0 / CRITICAL_HEAD_ONE_IN);
	if head {
		ZombieHitPart::Head
	} else if draws.torso < 0.5 {
		ZombieHitPart::UpperTorso
	} else {
		ZombieHitPart::LowerTorso
	}
}

/// WM18: the damage `OnWeaponHitCharacter` carries: the damage number, multiplied by (counter - 2) x 1.5 for a zombie whose hit counter is 4 or more after
/// this hit.
pub fn damage_of_character_hit(
	damage_number: f32,
	hit_counter_after: u32,
) -> f32 {
	if hit_counter_after < INFLATION_FROM_HIT_COUNT {
		return damage_number;
	}
	damage_number * (hit_counter_after as f32 - INFLATION_COUNTER_OFFSET) * INFLATION_PER_HIT
}

#[cfg(test)]
mod tests {
	use super::*;

	/// Counts of each part over a regular grid of the three draws, which is as even as a random sample can be.
	fn shares(critical: bool) -> [f64; 3] {
		const STEPS: usize = 84;
		let mut counts = [0usize; 3];
		for torso in 0..STEPS {
			for head in 0..STEPS {
				for critical_head in 0..STEPS {
					let draws = HitPartDraws {
						torso: (torso as f64 + 0.5) / STEPS as f64,
						head: (head as f64 + 0.5) / STEPS as f64,
						critical_head: (critical_head as f64 + 0.5) / STEPS as f64,
					};
					let slot = match hit_event_part(critical, draws) {
						ZombieHitPart::UpperTorso => 0,
						ZombieHitPart::LowerTorso => 1,
						ZombieHitPart::Head => 2,
					};
					counts[slot] += 1;
				}
			}
		}
		let total = (STEPS * STEPS * STEPS) as f64;
		counts.map(|count| count as f64 / total)
	}

	// ledger: weapon.melee.hitpart.001
	#[test]
	fn a_plain_swing_names_the_upper_torso_the_lower_torso_and_the_head_by_three_sevenths_three_sevenths_and_one_seventh()
	 {
		let [upper, lower, head] = shares(false);
		assert!((upper - 3.0 / 7.0).abs() < 0.01, "{upper}");
		assert!((lower - 3.0 / 7.0).abs() < 0.01, "{lower}");
		assert!((head - 1.0 / 7.0).abs() < 0.01, "{head}");
	}

	// ledger: weapon.melee.hitpart.001
	#[test]
	fn a_critical_swing_names_the_head_three_sevenths_of_the_time() {
		let [upper, lower, head] = shares(true);
		assert!((upper - 2.0 / 7.0).abs() < 0.01, "{upper}");
		assert!((lower - 2.0 / 7.0).abs() < 0.01, "{lower}");
		assert!((head - 3.0 / 7.0).abs() < 0.01, "{head}");
	}

	// ledger: weapon.melee.events.001
	#[test]
	fn the_damage_of_a_character_hit_is_inflated_from_the_fourth_hit_on_a_zombie() {
		assert_eq!(damage_of_character_hit(2.0, 3), 2.0);
		assert_eq!(damage_of_character_hit(2.0, 4), 2.0 * 2.0 * 1.5);
		assert_eq!(damage_of_character_hit(2.0, 6), 2.0 * 4.0 * 1.5);
	}
}
