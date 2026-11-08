//! The changes a character, a script or the world makes to the state of an object, and the rules that decide them
//! (spec `spec/sim/doors-windows.md` D4, W4, W5, B1 to B4).
//!
//! A change is a plain value so it can wait in the world's command list (`crate::edit::WorldEdit::ChangeObject`). Working out the
//! new state is a pure function of the old state and the change; nothing here touches the world.

use super::ObjectState;
use super::barricade::Barricade;
use super::door::{DoorLock, DoorState};
use super::window::WindowState;

/// One change to an object's state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StateChange {
	/// A character opens a door or a window. A locked door gives way only to a key whose number is the door's (D4): the lock is cleared
	/// and the door opens in one step. The keys are the numbers of the keys the character carries, loose or on a ring.
	Open {
		keys: Vec<i32>,
	},
	/// A character shuts a door or a window. Shutting is never refused and leaves the lock as it was (D4).
	Close,
	/// A door or window is locked.
	Lock,
	/// A door is locked by key.
	LockWithKey,
	/// A door or window is unlocked.
	Unlock,
	/// W4: the glass breaks; the window then lets a character through.
	SmashGlass,
	/// W4: the broken glass is taken out.
	RemoveGlass,
	/// W5: a curtain is drawn (closed) or opened.
	SetCurtain {
		open: bool,
	},
	/// A light switch is turned on or off. Whether there is power is the caller's rule (electricity E4).
	SwitchLight {
		on: bool,
	},
	/// B6: an empty barricade is put up; planks, a sheet or bars follow. It stops walking as soon as it stands.
	StartBarricade,
	/// B1: a plank of this health goes on the door or window.
	AddPlank {
		health: i32,
	},
	/// B2: a metal sheet of this health goes on.
	AddMetalSheet {
		health: i32,
	},
	/// B2: metal bars of this health go on.
	AddMetalBars {
		health: i32,
	},
	/// B4: the last plank comes off.
	RemovePlank,
	/// F4: a thump takes this much health from the barricade (the last plank, or the metal sheet). A barricade with nothing left comes off.
	HurtBarricade {
		amount: i32,
	},
}

/// Why a change was refused. The object keeps its state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeRefused {
	/// The object is not the kind of thing the change is for (a plank on a curtain, a smashed door).
	WrongKind,
	/// D4: a locked door and no key with its number.
	Locked,
	/// D2: double doors and garage doors take no barricade.
	BarricadeNotAllowed,
}

impl ObjectState {
	/// The state after `change`. `barricade_allowed` is whether the object's sprite takes a barricade (D2). A change that is allowed and
	/// changes nothing (a fifth plank, a plank after a sheet: B1, B3) returns the state as it was.
	pub fn after(
		self,
		change: &StateChange,
		barricade_allowed: bool,
	) -> Result<ObjectState, ChangeRefused> {
		match self {
			ObjectState::Door(door) => {
				door_after(door, change, barricade_allowed).map(ObjectState::Door)
			}
			ObjectState::Window(window) => {
				window_after(window, change, barricade_allowed).map(ObjectState::Window)
			}
			ObjectState::Curtain {
				..
			} => match change {
				StateChange::SetCurtain {
					open,
				} => Ok(ObjectState::Curtain {
					open: *open,
				}),
				_ => Err(ChangeRefused::WrongKind),
			},
			ObjectState::LightSwitch {
				..
			} => match change {
				StateChange::SwitchLight {
					on,
				} => Ok(ObjectState::LightSwitch {
					on: *on,
				}),
				_ => Err(ChangeRefused::WrongKind),
			},
			ObjectState::Plain => Err(ChangeRefused::WrongKind),
		}
	}
}

fn door_after(
	mut door: DoorState,
	change: &StateChange,
	barricade_allowed: bool,
) -> Result<DoorState, ChangeRefused> {
	match change {
		StateChange::Open {
			keys,
		} => {
			if door.lock != DoorLock::Unlocked {
				if !door.is_opened_by(keys) {
					return Err(ChangeRefused::Locked);
				}
				door.lock = DoorLock::Unlocked;
			}
			door.open = true;
		}
		StateChange::Close => door.open = false,
		StateChange::Lock => door.lock = DoorLock::Locked,
		StateChange::LockWithKey => door.lock = DoorLock::LockedByKey,
		StateChange::Unlock => door.lock = DoorLock::Unlocked,
		other => door.barricade = barricade_after(door.barricade, other, barricade_allowed)?,
	}
	Ok(door)
}

fn window_after(
	mut window: WindowState,
	change: &StateChange,
	barricade_allowed: bool,
) -> Result<WindowState, ChangeRefused> {
	match change {
		StateChange::Open {
			..
		} => window.open = true,
		StateChange::Close => window.open = false,
		StateChange::Lock => window.locked = true,
		StateChange::Unlock => window.locked = false,
		StateChange::SmashGlass => {
			window.smashed = true;
			window.glass_removed = false;
		}
		StateChange::RemoveGlass => window.glass_removed = true,
		StateChange::LockWithKey => return Err(ChangeRefused::WrongKind),
		other => window.barricade = barricade_after(window.barricade, other, barricade_allowed)?,
	}
	Ok(window)
}

/// The barricade after a change of its pieces. A change that is not about barricades is for another kind of object.
fn barricade_after(
	current: Option<Barricade>,
	change: &StateChange,
	barricade_allowed: bool,
) -> Result<Option<Barricade>, ChangeRefused> {
	let mut barricade = current.unwrap_or_else(Barricade::empty);
	match change {
		StateChange::StartBarricade => require(barricade_allowed)?,
		StateChange::AddPlank {
			health,
		} => {
			require(barricade_allowed)?;
			barricade.add_plank(*health);
		}
		StateChange::AddMetalSheet {
			health,
		} => {
			require(barricade_allowed)?;
			barricade.add_metal_sheet(*health);
		}
		StateChange::AddMetalBars {
			health,
		} => {
			require(barricade_allowed)?;
			barricade.add_metal_bars(*health);
		}
		StateChange::RemovePlank => {
			barricade.remove_plank();
			return Ok((!barricade.is_empty()).then_some(barricade).or(None));
		}
		StateChange::HurtBarricade {
			amount,
		} => {
			let Some(mut barricade) = current else {
				return Ok(None);
			};
			barricade.hurt(*amount);
			return Ok((!barricade.is_empty()).then_some(barricade));
		}
		_ => return Err(ChangeRefused::WrongKind),
	}
	Ok(Some(barricade))
}

fn require(barricade_allowed: bool) -> Result<(), ChangeRefused> {
	if barricade_allowed {
		Ok(())
	} else {
		Err(ChangeRefused::BarricadeNotAllowed)
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const KEY: i32 = 77;

	fn locked_door(lock: DoorLock) -> ObjectState {
		ObjectState::Door(DoorState {
			lock,
			key_number: KEY,
			..DoorState::default()
		})
	}

	fn open_with(keys: &[i32]) -> StateChange {
		StateChange::Open {
			keys: keys.to_vec(),
		}
	}

	// spec: D4: an unlocked door opens and shuts; a locked door is refused without its key and a matching key clears both flags and opens.
	#[test]
	fn a_locked_door_opens_only_for_a_key_with_its_number() {
		for lock in [DoorLock::Locked, DoorLock::LockedByKey] {
			let door = locked_door(lock);
			assert_eq!(door.after(&open_with(&[]), true), Err(ChangeRefused::Locked));
			assert_eq!(door.after(&open_with(&[KEY + 1, 3]), true), Err(ChangeRefused::Locked));
			let opened = door.after(&open_with(&[3, KEY]), true).unwrap();
			let ObjectState::Door(opened) = opened else {
				panic!("a door stays a door");
			};
			assert!(opened.open);
			assert_eq!(opened.lock, DoorLock::Unlocked);
		}
		let plain = locked_door(DoorLock::Unlocked);
		let open = plain.after(&open_with(&[]), true).unwrap();
		let shut = open.after(&StateChange::Close, true).unwrap();
		assert_eq!(shut, plain);
	}

	// spec: D1: shutting a locked door does not unlock it; locking by key implies locked.
	#[test]
	fn the_lock_changes_do_not_touch_the_open_flag() {
		let open = ObjectState::Door(DoorState {
			open: true,
			..DoorState::default()
		});
		let ObjectState::Door(locked) = open.after(&StateChange::LockWithKey, true).unwrap() else {
			panic!("a door stays a door");
		};
		assert!(locked.open && locked.lock == DoorLock::LockedByKey);
		let ObjectState::Door(back) =
			ObjectState::Door(locked).after(&StateChange::Unlock, true).unwrap()
		else {
			panic!("a door stays a door");
		};
		assert_eq!(back.lock, DoorLock::Unlocked);
	}

	// spec: W4: smashing sets smashed and clears glass-removed; removing the glass then sets it; nothing else changes.
	#[test]
	fn smashing_a_window_then_removing_the_glass() {
		let window = ObjectState::Window(WindowState::default());
		let smashed = window.after(&StateChange::SmashGlass, true).unwrap();
		let ObjectState::Window(state) = smashed else {
			panic!("a window stays a window");
		};
		assert!(state.smashed && !state.glass_removed && !state.open);
		let ObjectState::Window(cleared) = smashed.after(&StateChange::RemoveGlass, true).unwrap()
		else {
			panic!("a window stays a window");
		};
		assert!(cleared.smashed && cleared.glass_removed);
		let ObjectState::Window(again) =
			ObjectState::Window(cleared).after(&StateChange::SmashGlass, true).unwrap()
		else {
			panic!("a window stays a window");
		};
		assert!(!again.glass_removed);
	}

	// spec: D2, B1, B3, B4.
	#[test]
	fn planks_go_on_and_come_off_and_some_doors_take_none() {
		let door = ObjectState::Door(DoorState::default());
		assert_eq!(
			door.after(
				&StateChange::AddPlank {
					health: 1000
				},
				false
			),
			Err(ChangeRefused::BarricadeNotAllowed)
		);
		let one = door
			.after(
				&StateChange::AddPlank {
					health: 1000,
				},
				true,
			)
			.unwrap();
		assert_eq!(one.barricade().map(Barricade::planks), Some(1));
		let sheet_refused = one
			.after(
				&StateChange::AddMetalSheet {
					health: 5000,
				},
				true,
			)
			.unwrap();
		assert_eq!(sheet_refused, one, "a sheet after planks is ignored");
		assert_eq!(one.after(&StateChange::RemovePlank, true).unwrap(), door);
		assert_eq!(door.after(&StateChange::RemovePlank, true).unwrap(), door);
	}

	// spec: W5: a curtain is drawn and opened again; a light switch is switched.
	#[test]
	fn curtains_and_switches_take_their_own_changes_only() {
		let curtain = ObjectState::Curtain {
			open: true,
		};
		assert_eq!(
			curtain.after(
				&StateChange::SetCurtain {
					open: false
				},
				true
			),
			Ok(ObjectState::Curtain {
				open: false
			})
		);
		assert_eq!(curtain.after(&StateChange::Close, true), Err(ChangeRefused::WrongKind));
		let switch = ObjectState::LightSwitch {
			on: false,
		};
		assert_eq!(
			switch.after(
				&StateChange::SwitchLight {
					on: true
				},
				true
			),
			Ok(ObjectState::LightSwitch {
				on: true
			})
		);
		assert_eq!(
			ObjectState::Plain.after(&StateChange::Close, true),
			Err(ChangeRefused::WrongKind)
		);
	}
}
