//! Which part of the body a landed attack hits (spec player-danger DG5).

use pz_core::WorldRng;

use crate::logic::body_parts::BodyPart;
use crate::logic::zombie_attack::side::AttackSide;

/// DG5: one attack in this many may reach the groin.
const GROIN_ONE_IN: u64 = 10;
/// DG5: the parts from the hands to the groin are indices 0 to 10 of the body's order; without the groin 0 to 9.
const PARTS_THROUGH_GROIN: u64 = 11;
const PARTS_THROUGH_NECK: u64 = 10;
/// DG5: from behind, the chance in percent of the neck is this per attacker plus the base.
const NECK_PERCENT_PER_ATTACKER: u64 = 10;
const NECK_PERCENT_BASE: u64 = 5;
const PERCENT: u64 = 100;
/// DG5: the head or the neck stays the part with this chance in percent in front, behind and at the side.
const HEAD_STAYS_FRONT: u64 = 71;
const HEAD_STAYS_BEHIND: u64 = 91;
const HEAD_STAYS_SIDE: u64 = 81;
/// DG5: otherwise the part becomes one of the hands, arms and torso, indices 0 to 7.
const PARTS_THROUGH_LOWER_TORSO: u64 = 8;
/// DG5: a crawler's attack reaches the lower body only: one in ten any part from the groin to the feet, otherwise from the upper leg down.
const CRAWLER_GROIN_ONE_IN: u64 = 10;
const FIRST_LEG_INDEX: u64 = 11;
const GROIN_INDEX: u64 = 10;
const BODY_PART_COUNT_U64: u64 = 17;

fn part_at(index: u64) -> BodyPart {
	BodyPart::ALL[index as usize]
}

fn head_stays_percent(side: AttackSide) -> u64 {
	match side {
		AttackSide::Front => HEAD_STAYS_FRONT,
		AttackSide::Behind => HEAD_STAYS_BEHIND,
		AttackSide::Left | AttackSide::Right => HEAD_STAYS_SIDE,
	}
}

/// DG5: the part a standing zombie hits: from the hands to the neck, one attack in ten also the groin; from behind the neck with a chance
/// by the attackers; a head or neck that is not kept becomes one of the hands, arms and torso.
pub fn attacked_part(
	side: AttackSide,
	attackers: u32,
	rng: &mut WorldRng,
) -> BodyPart {
	let reach = if rng.below(GROIN_ONE_IN) == 0 {
		PARTS_THROUGH_GROIN
	} else {
		PARTS_THROUGH_NECK
	};
	let mut part = part_at(rng.below(reach));
	let neck_percent = NECK_PERCENT_PER_ATTACKER * u64::from(attackers.max(1)) + NECK_PERCENT_BASE;
	if side == AttackSide::Behind && rng.below(PERCENT) < neck_percent {
		part = BodyPart::Neck;
	}
	let is_head_or_neck = matches!(part, BodyPart::Head | BodyPart::Neck);
	if is_head_or_neck && rng.below(PERCENT) >= head_stays_percent(side) {
		part = part_at(rng.below(PARTS_THROUGH_LOWER_TORSO));
	}
	part
}

/// DG4: the part a crawler hits, in the lower body.
pub fn crawler_part(rng: &mut WorldRng) -> BodyPart {
	let first = if rng.below(CRAWLER_GROIN_ONE_IN) == 0 {
		GROIN_INDEX
	} else {
		FIRST_LEG_INDEX
	};
	part_at(first + rng.below(BODY_PART_COUNT_U64 - first))
}

#[cfg(test)]
mod tests {
	use super::*;

	/// The share of each part over `draws` attacks, in the body's order.
	fn shares(
		side: AttackSide,
		attackers: u32,
		draws: u32,
	) -> [f64; 17] {
		let mut rng = WorldRng::from_seed(5);
		let mut counts = [0u32; 17];
		for _ in 0..draws {
			counts[attacked_part(side, attackers, &mut rng).index()] += 1;
		}
		counts.map(|count| f64::from(count) / f64::from(draws))
	}

	fn within(
		shares: &[f64; 17],
		expected: &[(BodyPart, f64)],
	) {
		// 5 sigma of a share of 0.1 over 200,000 draws is 0.0034
		for &(part, share) in expected {
			assert!(
				(shares[part.index()] - share).abs() < 0.0035,
				"{part:?} {} against {share}",
				shares[part.index()]
			);
		}
	}

	// spec DG5: front: indices 0 to 7 each 0.1063, head and neck each 0.0704, groin 0.0091; the legs none.
	#[test]
	fn the_front_shares_of_the_parts() {
		let found = shares(AttackSide::Front, 1, 200_000);
		within(
			&found,
			&[
				(BodyPart::HandLeft, 0.1063),
				(BodyPart::TorsoLower, 0.1063),
				(BodyPart::Head, 0.0704),
				(BodyPart::Neck, 0.0704),
				(BodyPart::Groin, 0.0091),
				(BodyPart::UpperLegLeft, 0.0),
			],
		);
	}

	// spec DG5: behind: indices 0 to 7 each 0.0878, head 0.0766, neck 0.2131, groin 0.0077; at the side 0.1038, 0.0803, 0.0091.
	#[test]
	fn the_shares_behind_and_at_the_side() {
		within(
			&shares(AttackSide::Behind, 1, 200_000),
			&[
				(BodyPart::HandRight, 0.0878),
				(BodyPart::Head, 0.0766),
				(BodyPart::Neck, 0.2131),
				(BodyPart::Groin, 0.0077),
			],
		);
		within(
			&shares(AttackSide::Left, 1, 200_000),
			&[
				(BodyPart::HandRight, 0.1038),
				(BodyPart::Head, 0.0803),
				(BodyPart::Neck, 0.0803),
				(BodyPart::Groin, 0.0091),
			],
		);
	}

	// spec DG5: more attackers from behind raise the neck chance to 25 and 35 percent: the neck's share follows.
	#[test]
	fn more_attackers_behind_raise_the_neck() {
		let neck_of =
			|attackers| shares(AttackSide::Behind, attackers, 100_000)[BodyPart::Neck.index()];
		assert!(neck_of(2) > neck_of(1) + 0.03);
		assert!(neck_of(3) > neck_of(2) + 0.03);
	}

	// spec DG4: a crawler hits the lower body: parts from the upper leg to the foot, one in ten drawn from the groin down.
	#[test]
	fn a_crawler_hits_the_legs_and_now_and_then_the_groin() {
		let mut rng = WorldRng::from_seed(9);
		let mut groin = 0;
		for _ in 0..20_000 {
			let part = crawler_part(&mut rng);
			assert!(part.index() >= GROIN_INDEX as usize);
			groin += usize::from(part == BodyPart::Groin);
		}
		// one in ten draws the groin among seven parts: 1.4 percent of 20,000 is 286
		assert!((200..400).contains(&groin), "{groin}");
	}
}
