//! The noises the attackers' swings made, waiting for the zombies to hear them (spec `sim/player-combat.md` PA18).

/// A noise at a square: how far it carries, in squares, and how loud it is there (most noises of a swing have the same number for both; the sound a
/// weapon's hit makes is 5 far and 1 loud).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoiseMade {
	pub x: i32,
	pub y: i32,
	pub level: i32,
	pub radius: u32,
	pub volume: u32,
}

/// The noises of the swings, in the order they were made.
#[derive(Debug, Default)]
pub struct NoisesMade(pub Vec<NoiseMade>);
