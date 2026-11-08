//! The health of doors and windows, and the damage other plugins ask of them (spec `sim/doors-windows.md` D2, D7, W2, W4).
//!
//! A rule that hurts an object (a zombie's thump, a weapon hit, a collision) does not know what the object is or what breaking it
//! means. It posts an [`ObjectDamage`]; the World stage takes the health from the object and, when none is left, asks for the window to
//! smash or removes the door. An object not in [`ObjectHealth`] has the full health of its kind.

use std::collections::BTreeMap;

use crate::logic::view::SquarePos;

/// W2: every window is made with this health.
pub const WINDOW_HEALTH: i32 = 50;
/// D2: an ordinary door is made with this health. Gates have 100 and are not told apart.
// pzr:dev D042 every door is made with 500 health; gates, which have 100, are not told apart (the sprite property that marks them is not read)
pub const DOOR_HEALTH: i32 = 500;

/// F4: a thumpable wall piece is made with this health.
pub const WALL_PIECE_HEALTH: i32 = 300;
/// F4: a wall piece loses health in steps of this share of a point.
pub const EIGHTHS_PER_POINT: i32 = 8;

/// What a damage is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DamageTarget {
	/// The door or window itself; its kind is read from the square.
	#[default]
	Object,
	/// What is nailed or welded across the door or window: the object behind loses nothing (F4).
	Barricade,
	/// A player-built wall piece; its `amount` counts eighths of a point and nothing breaks when its health is gone (no rule is measured).
	WallPiece,
}

/// Damage to the object at a place in a square's list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObjectDamage {
	pub pos: SquarePos,
	/// The object's place in the square's list.
	pub index: usize,
	/// Health points to take off (eighths of a point for a wall piece).
	pub amount: i32,
	pub target: DamageTarget,
}

/// The damage asked since the World stage last ran, in the order asked.
#[derive(Debug, Default)]
pub struct ObjectDamageRequests(pub Vec<ObjectDamage>);

/// The health left of the objects that were hurt, kept in eighths of a point.
#[derive(Debug, Default)]
pub struct ObjectHealth(BTreeMap<(SquarePos, usize), i32>);

impl ObjectHealth {
	/// Takes `amount` from the object, which has `full` health when nothing has hurt it yet, and says what is left.
	pub fn take(
		&mut self,
		place: (SquarePos, usize),
		amount: i32,
		full: i32,
	) -> i32 {
		self.take_eighths(place, amount * EIGHTHS_PER_POINT, full)
	}

	/// Takes `eighths` of a point from the object (which has `full` health when nothing has hurt it yet) and says what is left, shown as
	/// the whole number of points not yet taken: a wall piece shows 300 until a whole point is gone (F4).
	pub fn take_eighths(
		&mut self,
		place: (SquarePos, usize),
		eighths: i32,
		full: i32,
	) -> i32 {
		let health = self.0.entry(place).or_insert(full * EIGHTHS_PER_POINT);
		*health -= eighths;
		points_shown(*health)
	}

	/// The health left of an object that was hurt, `None` when nothing has hurt it.
	pub fn left(
		&self,
		place: (SquarePos, usize),
	) -> Option<i32> {
		self.0.get(&place).copied().map(points_shown)
	}

	/// Forgets an object that was taken away.
	pub fn forget(
		&mut self,
		place: (SquarePos, usize),
	) {
		self.0.remove(&place);
	}
}

/// The health shown for `eighths` left: rounded up to the whole point.
fn points_shown(eighths: i32) -> i32 {
	eighths.div_euclid(EIGHTHS_PER_POINT) + i32::from(eighths.rem_euclid(EIGHTHS_PER_POINT) > 0)
}

#[cfg(test)]
mod tests {
	use super::*;

	// F4: a wall piece of 300 loses one shown point on the 8th eighth.
	#[test]
	fn eighths_show_as_whole_points_not_yet_taken() {
		let place = (SquarePos::new(1, 1, 0), 1);
		let mut health = ObjectHealth::default();
		let shown: Vec<i32> =
			(0..9).map(|_| health.take_eighths(place, 1, WALL_PIECE_HEALTH)).collect();
		assert_eq!(shown, [300, 300, 300, 300, 300, 300, 300, 299, 299]);
		assert_eq!(health.left(place), Some(299));
	}
}
