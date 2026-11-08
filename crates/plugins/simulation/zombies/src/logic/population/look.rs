//! What a population zombie is besides what every zombie is: its outfit and sex, its health, whether it sits, and the record that
//! keeps the first two when its area is left (spec `sim/zombie-population.md` P8, P12 to P14).

use pz_actors::placement::Position;

/// The name of an outfit (`Generic03`, `Police`). The clothes themselves are drawn from it when the zombie is dressed.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Outfit(pub String);

/// The outfit and the sex of a zombie. Both are kept over a reload (P14: 326 of 326).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZombieLook {
	/// The outfit it was made in.
	pub outfit: Outfit,
	/// Whether it is female.
	pub female: bool,
}

/// How much a zombie can take before it dies. Not kept over a reload: a record gets a new draw (P13).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ZombieHealth(pub f64);

/// Whether the zombie sits with its back to a wall. Only outdoor zombies do, about one in ten (P7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SitsAgainstWall(pub bool);

/// A zombie of an area nobody sees: where it stands and what it looks like. Nothing else is kept (P13, P14).
#[derive(Debug, Clone, PartialEq)]
pub struct ZombieRecord {
	/// Where it stood.
	pub position: Position,
	/// Its outfit and sex.
	pub look: ZombieLook,
	/// Whether it stood in a room. Room zombies come back in place; outdoor ones can be moved by the rearrangement of their area.
	pub indoor: bool,
}
