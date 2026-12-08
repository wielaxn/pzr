//! How a fighting zombie moves: the lunge toward the target and the stagger away from the one who hit it (spec `sim/client-rates.md`
//! Z2: every update moves the zombie while it lunges or staggers; F8: a short shuffle toward the body when eating starts).

use pz_actors::placement::{Facing, Position};
use pz_core::TickRate;

/// The squares a zombie moves in one tick at `speed` squares a second.
fn step_length(
	speed: f64,
	rate: TickRate,
) -> f64 {
	speed / f64::from(rate.per_second())
}

// pzr:dev D1712 a lunge builds up its speed linearly over 0.30 s (fitted to the stock's ring runs) instead of the animation's own travel
/// CR5: the share of its full speed a lunge has reached `seconds` after it began, when it builds up linearly over `ramp_s`.
pub fn lunge_build_up(
	seconds: f64,
	ramp_s: f64,
) -> f64 {
	if ramp_s <= 0.0 {
		1.0
	} else {
		(seconds / ramp_s).clamp(0.0, 1.0)
	}
}

/// One tick of a lunge: toward the target at the lunge speed, facing it, and no nearer than `contact` (F1: the lunge ends in contact).
pub fn lunge_step(
	from: Position,
	target: Position,
	speed: f64,
	contact: f64,
	rate: TickRate,
) -> (Position, Facing) {
	let (dx, dy) = (target.x - from.x, target.y - from.y);
	let distance = dx.hypot(dy);
	if distance == 0.0 {
		return (from, Facing::along(1.0, 0.0));
	}
	let moved = step_length(speed, rate).min((distance - contact).max(0.0));
	let position = Position {
		x: from.x + dx / distance * moved,
		y: from.y + dy / distance * moved,
		level: from.level,
	};
	(position, Facing::along(dx, dy))
}

/// One tick of the shuffle a zombie makes toward the body it has begun to eat: straight at it, and no nearer than `nearest` (F8).
pub fn eat_shuffle_step(
	from: Position,
	body: Position,
	speed: f64,
	nearest: f64,
	rate: TickRate,
) -> Position {
	let (dx, dy) = (body.x - from.x, body.y - from.y);
	let distance = dx.hypot(dy);
	if distance == 0.0 {
		return from;
	}
	let moved = step_length(speed, rate).min((distance - nearest).max(0.0));
	Position {
		x: from.x + dx / distance * moved,
		y: from.y + dy / distance * moved,
		level: from.level,
	}
}

/// One tick of a stagger: along `away`, with the zombie still facing where it faced.
pub fn stagger_step(
	from: Position,
	away: (f64, f64),
	speed: f64,
	rate: TickRate,
) -> Position {
	let moved = step_length(speed, rate);
	Position {
		x: from.x + away.0 * moved,
		y: from.y + away.1 * moved,
		level: from.level,
	}
}

/// The unit vector from the one who hit the zombie to the zombie: the way it is pushed. Standing in one place the push goes east.
pub fn away_from(
	zombie: Position,
	attacker: Position,
) -> (f64, f64) {
	let (dx, dy) = (zombie.x - attacker.x, zombie.y - attacker.y);
	let length = dx.hypot(dy);
	if length == 0.0 {
		(1.0, 0.0)
	} else {
		(dx / length, dy / length)
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_core::CLIENT_TICK_RATE;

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

	// spec Z2: a shambler lunges at 1.525 squares a second: 60 ticks cover 1.525 squares.
	#[test]
	fn a_lunge_covers_its_speed_in_a_second() {
		let mut here = at(0.0, 0.0);
		for _ in 0..60 {
			here = lunge_step(here, at(10.0, 0.0), 1.525, 0.68, CLIENT_TICK_RATE).0;
		}
		assert!((here.x - 1.525).abs() < 1e-9 && here.y == 0.0);
	}

	// spec CR5: a lunge starts slowly and is at full speed after the ramp.
	#[test]
	fn a_lunge_builds_up_to_its_full_speed() {
		assert_eq!(lunge_build_up(0.0, 0.3), 0.0);
		assert!((lunge_build_up(0.15, 0.3) - 0.5).abs() < 1e-12);
		assert_eq!(lunge_build_up(1.0, 0.3), 1.0);
		assert_eq!(lunge_build_up(0.1, 0.0), 1.0);
	}

	// spec F1: a lunge ends in contact, 0.68 squares from the target, never closer.
	#[test]
	fn a_lunge_stops_in_contact_with_the_target() {
		let (here, facing) = lunge_step(at(0.0, 0.0), at(0.7, 0.0), 3.985, 0.68, CLIENT_TICK_RATE);
		assert!((here.x - 0.02).abs() < 1e-12 && here.y == 0.0);
		assert_eq!(facing, Facing::along(1.0, 0.0));
		let (still, _) = lunge_step(here, at(0.7, 0.0), 3.985, 0.68, CLIENT_TICK_RATE);
		assert_eq!(still, here);
	}

	// spec F8: the eating shuffle is straight at the body, 0.33 squares a second, and stops 0.2 from it.
	#[test]
	fn the_eating_shuffle_goes_straight_at_the_body_and_stops_near_it() {
		let mut here = at(0.0, 0.0);
		for _ in 0..45 {
			here = eat_shuffle_step(here, at(0.0, 0.5), 0.33, 0.2, CLIENT_TICK_RATE);
		}
		assert!((here.y - 0.2475).abs() < 1e-9 && here.x == 0.0);
		let near = eat_shuffle_step(at(0.0, 0.0), at(0.0, 0.205), 0.33, 0.2, CLIENT_TICK_RATE);
		assert!((near.y - 0.005).abs() < 1e-9);
		assert_eq!(
			eat_shuffle_step(at(0.0, 0.0), at(0.0, 0.2), 0.33, 0.2, CLIENT_TICK_RATE),
			at(0.0, 0.0)
		);
	}

	// spec Z2: a shambler staggers back at 1.677 squares a second.
	#[test]
	fn a_stagger_moves_away_from_the_attacker() {
		let away = away_from(at(5.0, 5.0), at(5.0, 3.0));
		assert_eq!(away, (0.0, 1.0));
		let moved = stagger_step(at(5.0, 5.0), away, 1.677, CLIENT_TICK_RATE);
		assert!((moved.y - 5.0 - 1.677 / 60.0).abs() < 1e-12 && moved.x == 5.0);
	}
}
