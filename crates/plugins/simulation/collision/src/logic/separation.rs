//! Characters pushing each other apart (spec player-collision PK10, PK11, PK14, PK15).
//!
//! Two characters touch when the distance between them is below the sum of their widths and their heights differ by at most 0.3.
//! Every update each pushable character is moved directly away from each solid one that touches it, by an eighth of the overlap, so
//! two characters close the overlap by a quarter of it each update (measured by the stationary-zombie probe: 0.312 to 0.480 in five
//! updates against a rest distance of 0.54).

use crate::types::Body;

/// PK10: the width of a player.
pub const PLAYER_WIDTH: f64 = 0.24;
/// PK10: the width of a zombie.
pub const ZOMBIE_WIDTH: f64 = 0.3;
/// PK11: the share of the overlap a character is moved away by, each update, from each character that touches it. This is a share of
/// the update, not of the second: the stock applies it once per update at any update rate.
const OVERLAP_SHARE_PER_UPDATE: f64 = 1.0 / 8.0;
/// PK10: the height difference above which two characters do not touch.
const TOUCHING_HEIGHT: f64 = 0.3;

/// PK10: whether the two bodies touch.
pub fn touches(
	a: &Body,
	b: &Body,
) -> bool {
	(a.z - b.z).abs() <= TOUCHING_HEIGHT && (a.x - b.x).hypot(a.y - b.y) < a.width + b.width
}

/// PK11: how far `body` is moved by `other` (east, south). Nothing when they do not touch. Two bodies at exactly the same place are
/// pushed apart along east, so the result is defined.
pub fn pushed_by(
	body: &Body,
	other: &Body,
) -> (f64, f64) {
	if !touches(body, other) {
		return (0.0, 0.0);
	}
	let (dx, dy) = (body.x - other.x, body.y - other.y);
	let distance = dx.hypot(dy);
	let overlap = body.width + other.width - distance;
	let (away_x, away_y) = if distance > 0.0 {
		(dx / distance, dy / distance)
	} else {
		(1.0, 0.0)
	};
	(away_x * overlap * OVERLAP_SHARE_PER_UPDATE, away_y * overlap * OVERLAP_SHARE_PER_UPDATE)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn at(
		x: f64,
		y: f64,
		width: f64,
	) -> Body {
		Body {
			x,
			y,
			z: 0.0,
			width,
		}
	}

	/// Client-rates / probe `zoverlap`: a player and a zombie 0.312 apart rest at 0.54 (0.536 measured), and the distance after five
	/// updates was 0.480.
	#[test]
	fn a_player_and_a_zombie_settle_apart_by_the_measured_decay() {
		let mut player = at(0.0, 0.0, PLAYER_WIDTH);
		let mut zombie = at(0.312, 0.0, ZOMBIE_WIDTH);
		let mut at_five = 0.0;
		for update in 1..=40 {
			let (push_player, push_zombie) =
				(pushed_by(&player, &zombie), pushed_by(&zombie, &player));
			player.x += push_player.0;
			zombie.x += push_zombie.0;
			if update == 5 {
				at_five = zombie.x - player.x;
			}
		}
		assert!((at_five - 0.480).abs() < 0.02, "{at_five}");
		assert!((zombie.x - player.x - 0.54).abs() < 1e-3);
	}

	#[test]
	fn characters_on_other_levels_or_apart_do_not_touch() {
		let player = at(0.0, 0.0, PLAYER_WIDTH);
		assert_eq!(pushed_by(&player, &at(0.6, 0.0, ZOMBIE_WIDTH)), (0.0, 0.0));
		let upstairs = Body {
			z: 1.0,
			..at(0.1, 0.0, ZOMBIE_WIDTH)
		};
		assert_eq!(pushed_by(&player, &upstairs), (0.0, 0.0));
	}

	#[test]
	fn two_players_rest_at_0_48_and_two_zombies_at_0_6() {
		assert!(touches(&at(0.0, 0.0, PLAYER_WIDTH), &at(0.47, 0.0, PLAYER_WIDTH)));
		assert!(!touches(&at(0.0, 0.0, PLAYER_WIDTH), &at(0.49, 0.0, PLAYER_WIDTH)));
		assert!(touches(&at(0.0, 0.0, ZOMBIE_WIDTH), &at(0.59, 0.0, ZOMBIE_WIDTH)));
		assert!(!touches(&at(0.0, 0.0, ZOMBIE_WIDTH), &at(0.61, 0.0, ZOMBIE_WIDTH)));
	}

	#[test]
	fn bodies_in_the_same_place_are_pushed_along_east() {
		let push = pushed_by(&at(1.0, 1.0, PLAYER_WIDTH), &at(1.0, 1.0, PLAYER_WIDTH));
		assert!(push.0 > 0.0 && push.1 == 0.0);
	}
}
