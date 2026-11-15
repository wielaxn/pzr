//! The state of a door (spec `spec/sim/doors-windows.md` D1, D1b, D4).

use super::barricade::Barricade;

/// How a door is locked. A door locked by key is locked as well (D3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DoorLock {
	#[default]
	Unlocked,
	Locked,
	LockedByKey,
}

/// The key number of a door nobody has asked for one yet: no key fits it (world-interaction WI5 step 2: the number is filled from the building
/// the first time the door is tried).
pub const NO_KEY_NUMBER: i32 = -1;

/// A door: open or shut, locked or not, with the number of the key that fits it and what is barricaded across it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DoorState {
	pub open: bool,
	pub lock: DoorLock,
	/// The number a key must carry to open the door while it is locked (D4); [`NO_KEY_NUMBER`] when it has none.
	pub key_number: i32,
	pub barricade: Option<Barricade>,
}

impl Default for DoorState {
	fn default() -> DoorState {
		DoorState::unlocked(false)
	}
}

impl DoorState {
	/// A door with no lock and no barricade, open or shut.
	pub const fn unlocked(open: bool) -> DoorState {
		DoorState {
			open,
			lock: DoorLock::Unlocked,
			key_number: NO_KEY_NUMBER,
			barricade: None,
		}
	}

	/// D1, D1b: a shut door and any barricade stop walking across the edge, both ways; the lock plays no part.
	pub fn blocks_walking(&self) -> bool {
		!self.open || self.barricade.is_some()
	}

	/// D1b: a barricade of three planks or more, or a sheet, stops sight even on an open door.
	pub fn barricade_blocks_sight(&self) -> bool {
		self.barricade.is_some_and(|barricade| barricade.blocks_sight())
	}

	/// D4: whether a locked door gives way to one of these key numbers.
	pub fn is_opened_by(
		&self,
		keys: &[i32],
	) -> bool {
		self.key_number != NO_KEY_NUMBER && keys.contains(&self.key_number)
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	// spec: D1, D1b.
	#[test]
	fn a_shut_door_and_a_barricade_block_walking_and_the_lock_does_not() {
		let open = DoorState {
			open: true,
			..DoorState::default()
		};
		assert!(!open.blocks_walking());
		let locked = DoorState {
			open: true,
			lock: DoorLock::LockedByKey,
			..DoorState::default()
		};
		assert!(!locked.blocks_walking());
		assert!(DoorState::default().blocks_walking());
		let barred = DoorState {
			barricade: Some(Barricade::empty()),
			..open
		};
		assert!(barred.blocks_walking());
		assert!(!barred.barricade_blocks_sight());
	}
}
