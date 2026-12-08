//! The noises a melee hit on a character makes (spec `sim/player-combat.md` PA18; `sim/noise-hearing.md` N10, the source-only line).
//!
//! A swing that hits nothing makes none (measured, N10). Each noise has a radius and a volume that are the same number.

/// PA18: every hit makes this noise first.
const HIT_NOISE: u32 = 8;
/// PA18: then, in two cases of three, one hit in seven makes this one; in the third (always for a shove at the floor) a quieter one follows.
const LOUD_NOISE: u32 = 16;
const FOLLOW_UP_NOISE: u32 = 10;
/// PA18: a close kill makes only this.
const CLOSE_KILL_NOISE: u32 = 4;
/// N10 (source), measured on the stock (WPN-PROBE-SHOVE-1: 1080 of 1080 shoves, 600 of 600 stomps, 1000 of 1000 knife clicks): a weapon hit on a character also
/// makes a sound of this radius and volume, whatever else it makes (a close kill too).
pub const WEAPON_HIT_SOUND_RADIUS: u32 = 5;
pub const WEAPON_HIT_SOUND_VOLUME: u32 = 1;
/// The draws of PA18: one in three, then one in seven.
pub const FOLLOW_UP_ONE_IN: u64 = 3;
pub const LOUD_ONE_IN: u64 = 7;

/// Which hit it was.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HitNoiseKind {
	/// A knife kill from the front that stays a close kill.
	CloseKill,
	/// A shove at a lying target.
	FloorShove,
	Ordinary,
}

/// The radius (also the volume) of each noise the hit makes, in order. `follow_up_roll` is a draw below 3 and `loud_roll` one below 7.
pub fn hit_noises(kind: HitNoiseKind, follow_up_roll: u64, loud_roll: u64) -> Vec<u32> {
	if kind == HitNoiseKind::CloseKill {
		return vec![CLOSE_KILL_NOISE];
	}
	let mut noises = vec![HIT_NOISE];
	let follows_up = follow_up_roll == 0 || kind == HitNoiseKind::FloorShove;
	if follows_up {
		noises.push(FOLLOW_UP_NOISE);
	} else if loud_roll == 0 {
		noises.push(LOUD_NOISE);
	}
	noises
}

#[cfg(test)]
mod tests {
	use super::*;

	// PA18: 8, then 10 with chance 1 in 3 (always at a lying zombie's shove) or, otherwise, 16 with chance 1 in 7.
	#[test]
	fn a_hit_makes_eight_then_a_follow_up_by_the_draws() {
		assert_eq!(hit_noises(HitNoiseKind::Ordinary, 0, 3), vec![8, 10]);
		assert_eq!(hit_noises(HitNoiseKind::Ordinary, 1, 0), vec![8, 16]);
		assert_eq!(hit_noises(HitNoiseKind::Ordinary, 2, 4), vec![8]);
		assert_eq!(hit_noises(HitNoiseKind::FloorShove, 2, 0), vec![8, 10]);
	}

	#[test]
	fn a_close_kill_makes_only_four() {
		assert_eq!(hit_noises(HitNoiseKind::CloseKill, 0, 0), vec![4]);
	}
}
