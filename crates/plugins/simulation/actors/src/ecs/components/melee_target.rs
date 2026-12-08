//! What a melee swing reads of a character it could hit, kept up to date by the plugin that owns the character (spec `sim/player-combat.md` PA5, PA8, PA14).

use crate::logic::combat::hit_list::TargetPosture;

/// A character the swings of others can hit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeleeTarget {
	pub posture: TargetPosture,
	/// The count of recent hits on the character before the next one: the damage of the next hit escalates with it (combat-hit H1).
	pub recent_hits: u32,
	/// The health the character has before the next hit: the swing that makes the hit tells the Lua at once whether the hit kills.
	pub health: f32,
	/// The character has a target of its own: a swing from behind at one that has none is a surer critical (PA14).
	pub has_target: bool,
}

impl MeleeTarget {
	/// A character standing, never hit, with no target and health no hit takes.
	pub fn standing() -> MeleeTarget {
		MeleeTarget {
			posture: TargetPosture::Standing,
			recent_hits: 0,
			health: f32::MAX,
			has_target: false,
		}
	}
}
