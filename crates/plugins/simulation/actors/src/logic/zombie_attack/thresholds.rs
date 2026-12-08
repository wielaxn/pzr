//! The three thresholds of the wound roll of a zombie attack on a character (spec player-danger DG4; sandbox-effects SB-Z14).

use crate::logic::zombie_attack::side::AttackSide;

/// DG4: the thresholds before the terms, with one attacker and no weapon level.
const WOUND_BASE: i32 = 15;
const LACERATION_BASE: i32 = 65;
const BITE_BASE: i32 = 85;
/// DG4: each attacker beyond the first lowers the three thresholds by these.
const WOUND_PER_ATTACKER: i32 = 10;
const LACERATION_PER_ATTACKER: i32 = 15;
const BITE_PER_ATTACKER: i32 = 30;
/// DG4: the melee combat modifier by weapon level 0 to 10; no weapon in the primary hand counts as level 0.
const MELEE_MODIFIER: [i32; 11] = [-5, -2, 0, 1, 2, 3, 4, 5, 5, 6, 7];
/// DG4: Thick Skinned multiplies the wound threshold by this, Thin Skinned divides it.
const THICK_SKINNED_FACTOR: f64 = 1.3;
/// DG4: an inactive zombie raises all three.
const INACTIVE_ZOMBIE_BONUS: i32 = 20;

/// The terms behind and at the side add: what they take off the three thresholds (wound, laceration, bite).
const BEHIND_TERMS: [i32; 3] = [15, 35, 25];
/// More than this many attackers behind take `BEHIND_CROWD_TERMS` more off the laceration and bite thresholds.
const BEHIND_CROWD_FROM: u32 = 2;
const BEHIND_CROWD_TERMS: i32 = 15;
const SIDE_TERMS: [i32; 3] = [30, 27, 7];
/// `RearVulnerability` 2 gives these back behind and at the side.
const BEHIND_GIVEN_BACK: [i32; 3] = [7, 23, 17];
const SIDE_GIVEN_BACK: [i32; 3] = [15, 15, 4];
/// The sandbox option values of `RearVulnerability` that give back some and all of the terms.
const REAR_VULNERABILITY_SOME_BACK: u8 = 2;
const REAR_VULNERABILITY_ALL_BACK: u8 = 1;

/// The thresholds a roll of 0 to 99 must exceed: to wound at all, to make it a laceration, to make it a bite.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WoundThresholds {
	pub wound: i32,
	pub laceration: i32,
	pub bite: i32,
}

/// What the thresholds read.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThresholdInputs {
	/// The skill level of the weapon in the primary hand; `None` for bare hands or an item that is no weapon.
	pub weapon_level: Option<u8>,
	/// The zombies on the victim, at least 1.
	pub attackers: u32,
	pub thick_skinned: bool,
	pub thin_skinned: bool,
	/// The drag-down applies to this attack (DG10): the three start at 0.
	pub drag_down: bool,
	pub side: AttackSide,
	pub rear_vulnerability: u8,
	pub inactive_zombie: bool,
}

/// DG4: the melee combat modifier of the victim.
pub fn melee_modifier(weapon_level: Option<u8>) -> i32 {
	let level = usize::from(weapon_level.unwrap_or(0)).min(MELEE_MODIFIER.len() - 1);
	MELEE_MODIFIER[level]
}

fn skin_adjusted(
	wound: i32,
	inputs: &ThresholdInputs,
) -> i32 {
	if inputs.thick_skinned {
		(f64::from(wound) * THICK_SKINNED_FACTOR) as i32
	} else if inputs.thin_skinned {
		(f64::from(wound) / THICK_SKINNED_FACTOR) as i32
	} else {
		wound
	}
}

/// The terms of the side: what they take off the three thresholds, after `RearVulnerability` gave some or all back.
fn side_terms(inputs: &ThresholdInputs) -> [i32; 3] {
	if inputs.rear_vulnerability == REAR_VULNERABILITY_ALL_BACK {
		return [0; 3];
	}
	let (terms, given_back) = match inputs.side {
		AttackSide::Front => return [0; 3],
		AttackSide::Behind => (BEHIND_TERMS, BEHIND_GIVEN_BACK),
		AttackSide::Left | AttackSide::Right => (SIDE_TERMS, SIDE_GIVEN_BACK),
	};
	let mut taken = terms;
	if inputs.side == AttackSide::Behind && inputs.attackers > BEHIND_CROWD_FROM {
		taken[1] += BEHIND_CROWD_TERMS;
		taken[2] += BEHIND_CROWD_TERMS;
	}
	if inputs.rear_vulnerability == REAR_VULNERABILITY_SOME_BACK {
		for (term, back) in taken.iter_mut().zip(given_back) {
			*term -= back;
		}
	}
	taken
}

/// DG4: the thresholds in the stock's order (measured, P1.3): the weapon and attackers terms, the skin trait on the wound threshold, the
/// drag-down zeroing, the side terms, and last the inactive zombie.
pub fn wound_thresholds(inputs: &ThresholdInputs) -> WoundThresholds {
	let others = inputs.attackers.max(1) as i32 - 1;
	let mut wound = WOUND_BASE + melee_modifier(inputs.weapon_level) - WOUND_PER_ATTACKER * others;
	let mut laceration = LACERATION_BASE - LACERATION_PER_ATTACKER * others;
	let mut bite = BITE_BASE - BITE_PER_ATTACKER * others;
	wound = skin_adjusted(wound, inputs);
	if inputs.drag_down {
		(wound, laceration, bite) = (0, 0, 0);
	}
	let [wound_term, laceration_term, bite_term] = side_terms(inputs);
	wound -= wound_term;
	laceration -= laceration_term;
	bite -= bite_term;
	if inputs.inactive_zombie {
		wound += INACTIVE_ZOMBIE_BONUS;
		laceration += INACTIVE_ZOMBIE_BONUS;
		bite += INACTIVE_ZOMBIE_BONUS;
	}
	WoundThresholds {
		wound,
		laceration,
		bite,
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn inputs(
		side: AttackSide,
		rear_vulnerability: u8,
	) -> ThresholdInputs {
		ThresholdInputs {
			weapon_level: None,
			attackers: 1,
			thick_skinned: false,
			thin_skinned: false,
			drag_down: false,
			side,
			rear_vulnerability,
			inactive_zombie: false,
		}
	}

	fn thresholds(
		side: AttackSide,
		rear_vulnerability: u8,
	) -> (i32, i32, i32) {
		let found = wound_thresholds(&inputs(side, rear_vulnerability));
		(found.wound, found.laceration, found.bite)
	}

	// ledger: sim.danger.wound.roll.001
	// spec SB-Z14: the model column of the nine rows: (A, B, C) in front 10, 65, 85; behind 3: -5, 30, 60; 2: 2, 53, 77; side 3: -20, 38, 78;
	// 2: -5, 53, 82; and rear vulnerability 1 gives every side the front's.
	#[test]
	fn the_nine_rows_have_the_thresholds_of_the_table() {
		for rear in [3, 2, 1] {
			assert_eq!(thresholds(AttackSide::Front, rear), (10, 65, 85));
		}
		assert_eq!(thresholds(AttackSide::Behind, 3), (-5, 30, 60));
		assert_eq!(thresholds(AttackSide::Behind, 2), (2, 53, 77));
		assert_eq!(thresholds(AttackSide::Behind, 1), (10, 65, 85));
		assert_eq!(thresholds(AttackSide::Left, 3), (-20, 38, 78));
		assert_eq!(thresholds(AttackSide::Right, 2), (-5, 53, 82));
		assert_eq!(thresholds(AttackSide::Left, 1), (10, 65, 85));
	}

	// spec TR7.1: Thick Skinned int(10 x 1.3) = 13, Thin Skinned int(10 / 1.3) = 7 in front at level 0.
	#[test]
	fn the_skin_traits_change_the_wound_threshold() {
		let thick = ThresholdInputs {
			thick_skinned: true,
			..inputs(AttackSide::Front, 3)
		};
		let thin = ThresholdInputs {
			thin_skinned: true,
			..inputs(AttackSide::Front, 3)
		};
		assert_eq!(wound_thresholds(&thick).wound, 13);
		assert_eq!(wound_thresholds(&thin).wound, 7);
	}

	// spec DG4: weapon level 5 (modifier 3), Thick Skinned, behind, one attacker: A = int(18 x 1.3) - 15 = 8 in the source's order.
	#[test]
	fn the_skin_trait_comes_before_the_side_terms() {
		let careful = ThresholdInputs {
			weapon_level: Some(5),
			thick_skinned: true,
			..inputs(AttackSide::Behind, 3)
		};
		assert_eq!(wound_thresholds(&careful).wound, 8);
	}

	// spec DG4: two more attackers lower the thresholds; behind with more than two attackers takes 15 more off the other two.
	#[test]
	fn attackers_and_an_inactive_zombie_move_the_thresholds() {
		let three_behind = ThresholdInputs {
			attackers: 3,
			..inputs(AttackSide::Behind, 3)
		};
		let found = wound_thresholds(&three_behind);
		assert_eq!((found.wound, found.laceration, found.bite), (-25, -15, -15));
		let inactive = ThresholdInputs {
			inactive_zombie: true,
			..inputs(AttackSide::Front, 3)
		};
		assert_eq!(wound_thresholds(&inactive).wound, 30);
	}

	// spec DG4: weapon level 0 and bare hands are -5, then -2, 0, 1, 2, 3, 4, 5, 5, 6, 7 up to level 10.
	#[test]
	fn the_melee_modifier_follows_the_weapon_level() {
		assert_eq!(melee_modifier(None), -5);
		assert_eq!(melee_modifier(Some(0)), -5);
		assert_eq!(melee_modifier(Some(1)), -2);
		assert_eq!(melee_modifier(Some(10)), 7);
	}

	// spec DG10: a drag-down starts all three at 0 before the side terms.
	#[test]
	fn a_drag_down_zeroes_before_the_side_terms() {
		let from_behind = ThresholdInputs {
			drag_down: true,
			..inputs(AttackSide::Behind, 3)
		};
		let found = wound_thresholds(&from_behind);
		assert_eq!((found.wound, found.laceration, found.bite), (-15, -35, -25));
	}
}
