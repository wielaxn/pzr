//! Whether the bite of an attack lands, at the update a measured time after the attack started (spec `sim/zombie-catalogue.md` ZC3, ZC4 and
//! the "Oracle runs" of ZC-RUN-1).
//!
//! Measured: the wound lands 33 updates after the attack starts (121 of 144 wounds). A shove in front of the zombie prevents it (0 of 4 attacks that
//! reached the bite update; most front attacks end in a stagger before it); from behind it always lands (12 of 12 timed, 34 of 38 spammed); from the
//! side it lands in 11 of 27 shoving attacks, which leaves the source's three in four unresolved.

use pz_actors::placement::{Facing, Position};

use crate::logic::fight::tunables::BiteTunables;
use crate::logic::stats::SpeedKind;

/// Where the zombie is, seen from the one it bites.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
	Front,
	Side,
	Behind,
}

/// What came of the bite.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BiteVerdict {
	Lands,
	/// The victim is no longer near enough.
	OutOfReach,
	/// A wall or a closed door lies between them.
	Blocked,
	/// The victim's shove prevented it.
	Shoved,
}

/// What the verdict reads: the distance and the line, the victim's shove and the side the zombie is on, and the draw for the side.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BiteCase {
	pub kind: SpeedKind,
	pub distance: f64,
	pub line_clear: bool,
	pub victim_shoving: bool,
	pub side: Side,
	/// A draw of 0 to 99, used for a shove that meets the zombie at the side.
	pub side_roll: u64,
}

/// The side of the victim the zombie stands on: the angle between the victim's facing and the direction to the zombie.
pub fn side_of_zombie(
	victim: Position,
	victim_facing: Facing,
	zombie: Position,
	tunables: &BiteTunables,
) -> Side {
	let (dx, dy) = (zombie.x - victim.x, zombie.y - victim.y);
	let off = victim_facing.degrees_off(dx, dy);
	if off <= tunables.front_half_angle_degrees {
		Side::Front
	} else if off <= tunables.behind_from_degrees {
		Side::Side
	} else {
		Side::Behind
	}
}

/// The verdict on a bite.
pub fn judge_bite(
	case: &BiteCase,
	tunables: &BiteTunables,
) -> BiteVerdict {
	let reach = if case.kind == SpeedKind::Crawler {
		tunables.crawler_reach
	} else {
		tunables.reach
	};
	if case.distance > reach {
		return BiteVerdict::OutOfReach;
	}
	if !case.line_clear {
		return BiteVerdict::Blocked;
	}
	if case.victim_shoving && shove_prevents(case.side, case.side_roll, tunables) {
		return BiteVerdict::Shoved;
	}
	BiteVerdict::Lands
}

fn shove_prevents(
	side: Side,
	side_roll: u64,
	tunables: &BiteTunables,
) -> bool {
	match side {
		Side::Front => true,
		Side::Behind => false,
		Side::Side => side_roll > tunables.side_lands_roll_at_most,
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn at(
		x: f64,
		y: f64,
	) -> Position {
		Position {
			x,
			y,
			level: 0,
		}
	}

	fn case(
		side: Side,
		shoving: bool,
		roll: u64,
	) -> BiteCase {
		BiteCase {
			kind: SpeedKind::Shambler,
			distance: 0.68,
			line_clear: true,
			victim_shoving: shoving,
			side,
			side_roll: roll,
		}
	}

	// ZC-RUN-1: the zombie is in front within 45 degrees of the victim's facing, behind beyond 135, at the side between.
	#[test]
	fn the_side_is_read_from_the_victims_facing_in_the_bins_of_the_measurement() {
		let tunables = BiteTunables::default();
		let victim = at(5.0, 5.0);
		let east = Facing::along(1.0, 0.0);
		let side_of = |x: f64, y: f64| side_of_zombie(victim, east, at(x, y), &tunables);
		assert_eq!(side_of(6.0, 5.0), Side::Front);
		assert_eq!(side_of(6.0, 6.0), Side::Front);
		assert_eq!(side_of(5.0, 6.0), Side::Side);
		assert_eq!(side_of(5.0, 4.0), Side::Side);
		assert_eq!(side_of(4.0, 5.0), Side::Behind);
		assert_eq!(side_of(4.0, 6.0), Side::Side);
	}

	// ZC-RUN-1: with no shove the bite lands from every side.
	#[test]
	fn a_bite_lands_when_nobody_shoves() {
		let tunables = BiteTunables::default();
		for side in [Side::Front, Side::Side, Side::Behind] {
			assert_eq!(judge_bite(&case(side, false, 99), &tunables), BiteVerdict::Lands);
		}
	}

	// ZC-RUN-1b: a shove in front prevents the bite, a bite from behind always lands.
	#[test]
	fn a_shove_prevents_the_bite_in_front_and_never_from_behind() {
		let tunables = BiteTunables::default();
		assert_eq!(judge_bite(&case(Side::Front, true, 0), &tunables), BiteVerdict::Shoved);
		assert_eq!(judge_bite(&case(Side::Behind, true, 99), &tunables), BiteVerdict::Lands);
	}

	// ZC4 (source reading, unresolved): from the side the bite lands on a roll of 0 to 75 and is prevented above it.
	#[test]
	fn a_bite_from_the_side_of_a_shove_lands_on_the_sources_roll() {
		let tunables = BiteTunables::default();
		assert_eq!(judge_bite(&case(Side::Side, true, 75), &tunables), BiteVerdict::Lands);
		assert_eq!(judge_bite(&case(Side::Side, true, 76), &tunables), BiteVerdict::Shoved);
	}

	// ZC3: the victim must still be within a square (a crawler within 1.3) and no wall or closed door between.
	#[test]
	fn a_bite_needs_the_victim_near_and_a_clear_line() {
		let tunables = BiteTunables::default();
		let mut far = case(Side::Behind, false, 0);
		far.distance = 1.05;
		assert_eq!(judge_bite(&far, &tunables), BiteVerdict::OutOfReach);
		far.kind = SpeedKind::Crawler;
		assert_eq!(judge_bite(&far, &tunables), BiteVerdict::Lands);
		let mut walled = case(Side::Behind, false, 0);
		walled.line_clear = false;
		assert_eq!(judge_bite(&walled, &tunables), BiteVerdict::Blocked);
	}

	// ZC-RUN-1: the bite lands 33 updates after the attack starts.
	#[test]
	fn the_bite_delay_is_33_updates_at_the_measured_rate() {
		let delay = BiteTunables::default().delay_s;
		assert_eq!((delay * 60.0).round() as u64, 33);
	}
}
