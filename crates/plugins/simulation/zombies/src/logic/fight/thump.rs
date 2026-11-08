//! What one reported thump does to a door, a gate, a window, a barricade or a wall piece (spec `sim/zombie-behaviour.md` F4, F5 and B5,
//! `sim/doors-windows.md` D2, D7, W2).
//!
//! How often a zombie thumps is the client's; each thump it reports comes here. A window takes the zombie's strength from its health,
//! alone or in company. A door or a gate takes nothing from a lone zombie and the strength from two or more, plus 2 for each thumper when
//! the Strength option is Superhuman. A barricade of four planks or a metal sheet takes the strength from a single thumper and the door
//! or window behind loses nothing. A thumpable wall piece loses an eighth of a point per thumper. The damage goes to the world, which
//! keeps the health of its objects and breaks them. A crawler never thumps: it stands at the object in its attack state.

use pz_world::ObjectKind;
use pz_world::ecs::resources::object_health::DamageTarget;

use super::tunables::ThumpTunables;
use crate::logic::stats::SpeedKind;

/// What is thumped. A gate is a door for this purpose (F4: the gate and the door behave alike).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThumpTarget {
	Door,
	Window,
	/// What is nailed or welded across a door or window.
	Barricade,
	/// A player-built wall piece.
	WallPiece,
}

/// What a thump asks of the world.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThumpDamage {
	/// Whom the world takes the amount from.
	pub target: DamageTarget,
	/// Health points, or eighths of a point for a wall piece; 0 for a thump that does no damage.
	pub amount: i32,
}

/// What a thump on an object of this kind does, `None` for a kind that cannot be thumped here. A door or window that carries a barricade
/// is thumped as a barricade; `wall_piece` is the client's word that the object is a player-built wall piece.
pub fn thump_target_of(
	kind: ObjectKind,
	barricaded: bool,
	wall_piece: bool,
) -> Option<ThumpTarget> {
	match kind {
		ObjectKind::Door | ObjectKind::Window if barricaded => Some(ThumpTarget::Barricade),
		ObjectKind::Door => Some(ThumpTarget::Door),
		ObjectKind::Window => Some(ThumpTarget::Window),
		_ if wall_piece => Some(ThumpTarget::WallPiece),
		_ => None,
	}
}

/// Whether a zombie of this kind thumps at all (F5: a crawler stands at the object in its attack state and does no damage).
pub fn kind_thumps(kind: SpeedKind) -> bool {
	kind != SpeedKind::Crawler
}

/// F4: what one thump by a zombie of `strength` does when `thumpers` zombies thump the same target.
pub fn thump_damage(
	target: ThumpTarget,
	strength: i32,
	thumpers: u32,
	tunables: &ThumpTunables,
) -> ThumpDamage {
	let each = i32::try_from(thumpers).unwrap_or(i32::MAX);
	match target {
		ThumpTarget::Window => points(DamageTarget::Object, strength),
		ThumpTarget::Barricade => points(DamageTarget::Barricade, strength),
		ThumpTarget::WallPiece => {
			points(DamageTarget::WallPiece, each.saturating_mul(tunables.wall_eighths_per_thumper))
		}
		ThumpTarget::Door if thumpers < tunables.door_thumpers_needed => {
			points(DamageTarget::Object, 0)
		}
		ThumpTarget::Door => {
			let extra = if tunables.superhuman_option {
				tunables.superhuman_per_thumper.saturating_mul(each)
			} else {
				0
			};
			points(DamageTarget::Object, strength + extra)
		}
	}
}

fn points(
	target: DamageTarget,
	amount: i32,
) -> ThumpDamage {
	ThumpDamage {
		target,
		amount,
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn damage(
		target: ThumpTarget,
		strength: i32,
		thumpers: u32,
	) -> i32 {
		thump_damage(target, strength, thumpers, &ThumpTunables::default()).amount
	}

	fn superhuman_damage(
		strength: i32,
		thumpers: u32,
	) -> i32 {
		let tunables = ThumpTunables {
			superhuman_option: true,
			..ThumpTunables::default()
		};
		thump_damage(ThumpTarget::Door, strength, thumpers, &tunables).amount
	}

	// spec F4: a window takes the zombie's strength whatever the thumpers or the option.
	#[test]
	fn a_window_takes_the_strength_of_the_zombie() {
		for thumpers in 1..=3 {
			for strength in 1..=5 {
				assert_eq!(damage(ThumpTarget::Window, strength, thumpers), strength);
			}
		}
	}

	// spec F4: a door or gate takes nothing from one thumper and the strength 1 to 5 from two or three.
	#[test]
	fn a_door_needs_two_thumpers_and_takes_the_strength() {
		for strength in 1..=5 {
			assert_eq!(damage(ThumpTarget::Door, strength, 1), 0);
			assert_eq!(damage(ThumpTarget::Door, strength, 2), strength);
			assert_eq!(damage(ThumpTarget::Door, strength, 3), strength);
		}
	}

	// spec F4, option Strength 1: strength + 2 per thumper: 5 + 2 x 2 = 9, 5 + 2 x 3 = 11, 1 + 2 x 2 = 5, 1 + 2 x 3 = 7; still nothing from one.
	#[test]
	fn the_superhuman_option_adds_two_per_thumper() {
		assert_eq!(superhuman_damage(5, 1), 0);
		assert_eq!(superhuman_damage(5, 2), 9);
		assert_eq!(superhuman_damage(5, 3), 11);
		assert_eq!(superhuman_damage(1, 2), 5);
		assert_eq!(superhuman_damage(1, 3), 7);
	}

	// spec F4: a barricade takes the strength from one thumper, and the thump is for the barricade; a wall piece an eighth per thumper.
	#[test]
	fn a_barricade_takes_the_strength_and_a_wall_an_eighth_per_thumper() {
		let tunables = ThumpTunables::default();
		let planks = thump_damage(ThumpTarget::Barricade, 3, 1, &tunables);
		assert_eq!((planks.target, planks.amount), (DamageTarget::Barricade, 3));
		for thumpers in 1..=3 {
			let wall = thump_damage(ThumpTarget::WallPiece, 5, thumpers, &tunables);
			assert_eq!((wall.target, wall.amount), (DamageTarget::WallPiece, thumpers as i32));
		}
	}

	#[test]
	fn what_is_thumped_follows_the_object_its_barricade_and_the_clients_word() {
		let target = |kind, barricaded, wall| thump_target_of(kind, barricaded, wall);
		assert_eq!(target(ObjectKind::Door, false, false), Some(ThumpTarget::Door));
		assert_eq!(target(ObjectKind::Window, false, false), Some(ThumpTarget::Window));
		assert_eq!(target(ObjectKind::Door, true, false), Some(ThumpTarget::Barricade));
		assert_eq!(target(ObjectKind::Window, true, false), Some(ThumpTarget::Barricade));
		assert_eq!(target(ObjectKind::Plain, false, true), Some(ThumpTarget::WallPiece));
		assert_eq!(target(ObjectKind::Curtain, false, false), None);
	}

	// spec F5: a crawler never thumps.
	#[test]
	fn only_a_crawler_does_not_thump() {
		assert!(!kind_thumps(SpeedKind::Crawler));
		assert!(kind_thumps(SpeedKind::Shambler) && kind_thumps(SpeedKind::Sprinter));
	}
}
