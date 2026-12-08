//! The kind of wound a zombie attack makes (spec `sim/injury-medicine.md` W1; the roll that chooses it is
//! `zombie_attack::wound_roll`, the numbers it sets `body_health::new_wound`).

/// The kind of wound a zombie attack makes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZombieWoundKind {
	Bite,
	Laceration,
	Scratch,
}
