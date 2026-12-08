//! Which side of the victim a zombie attacks from (spec player-danger DG2).

use crate::logic::placement::{Facing, Position};

/// The cosine of the angle between the victim's facing and the direction to the zombie above which the zombie is in front.
const FRONT_COSINE: f64 = 0.7;
/// The cosine below which the zombie is behind.
const BEHIND_COSINE: f64 = -0.5;
/// The width of the float noise at the cosine limits: a zombie exactly at 120 degrees (measured behind) computes a cosine a hair above -0.5.
const COSINE_NOISE: f64 = 1.0e-9;

/// DG9: the reaction a crawler's bite sets, whatever the side (its clip is `hitreaction-crawlerBite`).
const CRAWLER_BITE_REACTION: &str = "CrawlerBite";

/// Where the zombie stands, seen from the victim.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttackSide {
	Front,
	Behind,
	Left,
	Right,
}

impl AttackSide {
	/// DG2: the cosine above 0.7 is front (within 45.6 degrees), below -0.5 behind (more than 120 degrees), anything else is left or right by
	/// the sign of the cross product: the zombie toward +y of a victim facing +x is left (measured, P1.9).
	pub fn of_attacker(
		victim: Position,
		facing: Facing,
		attacker: Position,
	) -> AttackSide {
		let (dx, dy) = (attacker.x - victim.x, attacker.y - victim.y);
		let length = dx.hypot(dy);
		if length == 0.0 {
			return AttackSide::Front;
		}
		let (fx, fy) = (facing.0.cos(), facing.0.sin());
		let cosine = (fx * dx + fy * dy) / length;
		if cosine > FRONT_COSINE {
			AttackSide::Front
		} else if cosine < BEHIND_COSINE + COSINE_NOISE {
			AttackSide::Behind
		} else if fx * dy - fy * dx > 0.0 {
			AttackSide::Left
		} else {
			AttackSide::Right
		}
	}

	/// DG2 and DG9: the reaction text of the victim's bite. A standing zombie gives `BiteLEFT` when the side test says right and
	/// `BiteRIGHT` when it says left, `Bite` for front and behind; a crawler's bite gives `CrawlerBite` at any side.
	pub fn reaction_text(
		self,
		from_crawler: bool,
	) -> &'static str {
		if from_crawler {
			return CRAWLER_BITE_REACTION;
		}
		match self {
			AttackSide::Right => "BiteLEFT",
			AttackSide::Left => "BiteRIGHT",
			AttackSide::Front | AttackSide::Behind => "Bite",
		}
	}

	pub fn is_side(self) -> bool {
		matches!(self, AttackSide::Left | AttackSide::Right)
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

	/// The side of a zombie `degrees` from +x toward +y, 1.5 squares from a victim at (5, 5) facing +x.
	fn side_at_degrees(degrees: u32) -> AttackSide {
		let angle = f64::from(degrees).to_radians();
		let zombie = at(5.0 + 1.5 * angle.cos(), 5.0 + 1.5 * angle.sin());
		AttackSide::of_attacker(at(5.0, 5.0), Facing::along(1.0, 0.0), zombie)
	}

	// ledger: sim.danger.side.001
	// spec DG2 (P1.9, measured): the zombie toward +y of a victim facing +x is left and gives `BiteRIGHT`; toward -y it is right and gives
	// `BiteLEFT`.
	#[test]
	fn the_zombie_toward_plus_y_of_a_victim_facing_plus_x_is_on_its_left() {
		let east = Facing::along(1.0, 0.0);
		let side = |x: f64, y: f64| AttackSide::of_attacker(at(5.0, 5.0), east, at(x, y));
		assert_eq!(side(6.0, 5.0), AttackSide::Front);
		assert_eq!(side(6.0, 5.9), AttackSide::Front);
		assert_eq!(side(5.0, 6.0), AttackSide::Left);
		assert_eq!(side(5.0, 4.0), AttackSide::Right);
		assert_eq!(side(4.0, 5.0), AttackSide::Behind);
		assert_eq!(side(4.6, 6.0), AttackSide::Left);
		assert_eq!(side(5.0, 6.0).reaction_text(false), "BiteRIGHT");
		assert_eq!(side(5.0, 4.0).reaction_text(false), "BiteLEFT");
	}

	// ledger: sim.danger.side.001
	// spec P1.9 (5-degree scan, 72 directions): 0 to 45 front, 50 to 115 left, 120 to 240 behind, 245 to 310 right, 315 to 355 front.
	#[test]
	fn the_angular_limits_of_the_sides_hold_at_every_five_degrees() {
		for degrees in (0..360).step_by(5) {
			let expected = match degrees {
				0..=45 | 315..=355 => AttackSide::Front,
				50..=115 => AttackSide::Left,
				120..=240 => AttackSide::Behind,
				_ => AttackSide::Right,
			};
			assert_eq!(side_at_degrees(degrees), expected, "{degrees} degrees");
		}
	}

	// spec DG2: left gives `BiteRIGHT`, right `BiteLEFT`, front and behind `Bite`; a crawler's bite gives `CrawlerBite` at any side (DG9).
	#[test]
	fn the_reaction_text_is_crossed_for_the_sides_and_a_crawler_sets_its_own() {
		assert_eq!(AttackSide::Right.reaction_text(false), "BiteLEFT");
		assert_eq!(AttackSide::Left.reaction_text(false), "BiteRIGHT");
		assert_eq!(AttackSide::Front.reaction_text(false), "Bite");
		assert_eq!(AttackSide::Behind.reaction_text(false), "Bite");
		for degrees in (0..360).step_by(45) {
			assert_eq!(side_at_degrees(degrees).reaction_text(true), "CrawlerBite", "{degrees}");
		}
	}
}
