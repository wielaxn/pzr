//! A sound made in the world (spec `sim/noise-hearing.md`, "Behaviour").
//!
//! Anything that makes noise tells the world one sound: a whole-number square and level, a radius, a volume and who made it.
//! The simulation keeps the sounds posted during a tick and hands them to the zombies in the next Zombies phase.

use pz_actors::placement::Position;

/// Who made a sound.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundSource {
	/// A player: footsteps, a shout, a shot.
	Player,
	/// A zombie: a thump on a window or a door. A sound made by a zombie never draws a zombie (N9).
	Zombie,
	/// Something of the world: a television, an alarm, a script.
	World,
}

/// One sound.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sound {
	/// East-west square.
	pub x: i32,
	/// North-south square.
	pub y: i32,
	/// The level.
	pub level: i32,
	/// How far it carries, in squares, before the listener's hearing statistic (a radius of 0 makes no sound).
	pub radius: u32,
	/// How strong it is at its own square; it falls to nothing at the listener's reach.
	pub volume: u32,
	/// Who made it.
	pub source: SoundSource,
}

impl Sound {
	/// The sound's place as a position in the middle of its square.
	pub fn place(&self) -> Position {
		Position::middle_of_square(self.x, self.y, self.level)
	}
}
