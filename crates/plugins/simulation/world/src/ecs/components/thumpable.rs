//! A player-built object that fills its square, or a compost bin: what a weapon blow takes health from (spec `sim/weapon-melee.md` WM12d).

/// What a built object is, for the rules a destroyed one follows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThumpableKind {
	/// A crate, a barricade frame or other built furniture.
	Built,
	/// A compost bin: when it is destroyed it adds the items its sprite names and drops what it holds.
	CompostBin,
}

// pzr:dev D1593 a built object and a compost bin exist in the simulation only as this entity, spawned by a test or a tool: no build action, saved object or map compost bin makes one
/// A whole-square object with a health of its own, standing at `PlacedAt`. A blow takes the weapon's door damage from `health` once and the object is destroyed when
/// the health is 0 or less.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Thumpable {
	pub kind: ThumpableKind,
	pub health: i32,
	pub max_health: i32,
}

/// WM12d: the health of a compost bin.
pub const COMPOST_BIN_HEALTH: i32 = 100;

impl Thumpable {
	/// A built object of this health.
	pub fn built(health: i32) -> Thumpable {
		Thumpable {
			kind: ThumpableKind::Built,
			health,
			max_health: health,
		}
	}

	/// A compost bin of 100 health.
	pub fn compost_bin() -> Thumpable {
		Thumpable {
			kind: ThumpableKind::CompostBin,
			health: COMPOST_BIN_HEALTH,
			max_health: COMPOST_BIN_HEALTH,
		}
	}
}
