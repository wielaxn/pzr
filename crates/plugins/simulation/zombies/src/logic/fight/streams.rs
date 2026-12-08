//! The named random streams of the fight (time-and-determinism rule 2).
//!
//! Every draw comes from a stream keyed by what it is about (a zombie, the one a wound lands on, which hit of the tick it is), never by
//! the order the work happens in. The tags are new keys: they do not move the streams of hearing or of the population.

use pz_core::WorldRng;

/// The draws of the fight.
#[derive(Debug, Clone, Copy)]
pub enum FightDraw {
	/// The starting health of a zombie.
	Health,
	/// The part of a zombie a hit lands on.
	HitPart,
	/// The kind of wound an attack makes.
	WoundKind,
	/// The draw that decides whether the clothing stops the wound.
	WoundBlocked,
	/// The healing time of the wound.
	WoundTime,
	/// How long a knocked-down zombie lies on the ground.
	LyingTime,
	/// The bleeding time of the wound.
	WoundBleeding,
	/// The roll that decides whether a bite from the side of a shoving player lands.
	BiteSide,
	/// Whether a weapon hit flags the zombie to become a crawler.
	CrawlerFlag,
	/// Whether a zombie steps back after the attack it begins.
	StepBack,
}

const STREAM_SALT: u64 = 0x9E37_79B9_7F4A_7C15;
/// Added to the tag so that no fight stream equals one the population makes with the same seed.
const FIGHT_TAG_BASE: u64 = 0x000F_1647;

/// The generator of one draw for one subject; `repeat` separates the second report about the subject in a tick from the first.
pub fn fight_stream(
	phase_seed: u64,
	draw: FightDraw,
	subject: u64,
	repeat: u64,
) -> WorldRng {
	let tag = (draw as u64 + FIGHT_TAG_BASE).wrapping_mul(STREAM_SALT);
	WorldRng::for_stream(
		phase_seed ^ tag,
		subject.rotate_left(17) ^ repeat.wrapping_mul(STREAM_SALT),
	)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_same_subject_gives_the_same_draws_and_another_draw_or_subject_other_ones() {
		let first = fight_stream(7, FightDraw::HitPart, 3, 0).next_u64();
		assert_eq!(first, fight_stream(7, FightDraw::HitPart, 3, 0).next_u64());
		assert_ne!(first, fight_stream(7, FightDraw::HitPart, 4, 0).next_u64());
		assert_ne!(first, fight_stream(7, FightDraw::WoundKind, 3, 0).next_u64());
		assert_ne!(first, fight_stream(7, FightDraw::HitPart, 3, 1).next_u64());
	}
}
