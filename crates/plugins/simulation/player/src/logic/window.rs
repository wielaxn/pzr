//! The open-window state's rules: what the state tries, how a struggle at a locked window comes out, and the panic of a player who keeps pressing the
//! interact key (spec world-interaction WI12).

use pz_world::WindowState;

/// WI12: a struggle's attempt breaks the lock of a locked window with this chance in percent...
pub const LOCK_BREAK_PERCENT: f64 = 10.0;
/// ...and with this one for a Burglar.
pub const BURGLAR_LOCK_BREAK_PERCENT: f64 = 5.0;

/// WI12: every press of the interact key during the state adds this to the panic value.
pub const PANIC_PER_PRESS: f64 = 0.6;
/// WI12: the panic value falls by this much for every second of game time.
pub const PANIC_FALL_PER_SECOND: f64 = 1.5;
/// WI12: the window is smashed when the panic value is above this.
pub const PANIC_SMASH_ABOVE: f64 = 5.0;

/// What the state's first animation announces: the sash gives way, or the player has to struggle with the lock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenOutcome {
	Success,
	Struggle,
}

/// WI12: a permanently locked window, or a locked one seen from outdoors, is a struggle; every other window gives way.
pub fn open_outcome(
	window: &WindowState,
	player_outdoors: bool,
) -> OpenOutcome {
	if window.permanently_locked || (window.locked && player_outdoors) {
		OpenOutcome::Struggle
	} else {
		OpenOutcome::Success
	}
}

/// WI12: how one finished attempt of a struggle came out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Attempt {
	/// A permanently locked window: the state ends in failure.
	Fails,
	/// The lock broke: the window is permanently locked and the state ends.
	LockBreaks,
	/// The lock gave way: the outcome becomes success.
	Opens,
	/// Another loop of the struggle.
	Struggles,
}

/// WI12: the base chance in percent by Strength: 1 below Strength 2, 4 at 2 and 3, 6 at 4 and 5, 10 at 6 and 7, 20 at 8 and above.
pub fn strength_base_chance(strength: i32) -> i32 {
	match strength {
		..=1 => 1,
		2..=3 => 4,
		4..=5 => 6,
		6..=7 => 10,
		_ => 20,
	}
}

/// WI12: one finished attempt at a window that is permanently locked or locked and seen from outdoors. A permanently locked window fails; the lock of
/// any other breaks with the chance of [`LOCK_BREAK_PERCENT`] (halved for a Burglar); else the lock gives way with the Strength's base chance plus one,
/// in percent; else the struggle goes on. `chance` answers whether a draw of that probability (0 to 1) came out.
pub fn attempt(
	window: &WindowState,
	strength: i32,
	burglar: bool,
	mut chance: impl FnMut(f64) -> bool,
) -> Attempt {
	if window.permanently_locked {
		return Attempt::Fails;
	}
	let breaking = if burglar {
		BURGLAR_LOCK_BREAK_PERCENT
	} else {
		LOCK_BREAK_PERCENT
	};
	if chance(breaking / 100.0) {
		return Attempt::LockBreaks;
	}
	if chance(f64::from(strength_base_chance(strength) + 1) / 100.0) {
		return Attempt::Opens;
	}
	Attempt::Struggles
}

/// WI12: the panic of pressing the interact key during the state: it rises with every fresh press and falls with game time; above [`PANIC_SMASH_ABOVE`]
/// the window is smashed.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct WindowPanic {
	pub value: f64,
	/// The key was down at the update before, so a key still down is not a fresh press.
	pub key_was_down: bool,
}

impl WindowPanic {
	/// The panic of a state that begins while the key is `key_down`: the press that began it is not counted.
	pub fn starting(key_down: bool) -> WindowPanic {
		WindowPanic {
			value: 0.0,
			key_was_down: key_down,
		}
	}

	/// One fresh press of the interact key.
	pub fn press(&mut self) {
		self.value += PANIC_PER_PRESS;
	}

	/// `seconds` of game time pass.
	pub fn fall(
		&mut self,
		seconds: f64,
	) {
		self.value = (self.value - PANIC_FALL_PER_SECOND * seconds).max(0.0);
	}

	/// One update: the panic falls by the time it covers, and a key that went down since the update before is a press.
	pub fn update(
		&mut self,
		key_down: bool,
		seconds: f64,
	) {
		self.fall(seconds);
		if key_down && !self.key_was_down {
			self.press();
		}
		self.key_was_down = key_down;
	}

	pub fn smashes(&self) -> bool {
		self.value > PANIC_SMASH_ABOVE
	}
}

#[cfg(test)]
mod tests {
	use pz_core::WorldRng;

	use super::*;

	fn locked() -> WindowState {
		WindowState {
			locked: true,
			..WindowState::default()
		}
	}

	// spec: WI12: perma-locked or locked and outdoors struggles; locked from the room side, and unlocked, give way.
	#[test]
	fn a_window_is_a_struggle_when_perma_locked_or_locked_and_seen_from_outdoors() {
		let perma = WindowState {
			permanently_locked: true,
			..WindowState::default()
		};
		assert_eq!(open_outcome(&perma, false), OpenOutcome::Struggle);
		assert_eq!(open_outcome(&perma, true), OpenOutcome::Struggle);
		assert_eq!(open_outcome(&locked(), true), OpenOutcome::Struggle);
		assert_eq!(open_outcome(&locked(), false), OpenOutcome::Success);
		assert_eq!(open_outcome(&WindowState::default(), true), OpenOutcome::Success);
	}

	// spec: WI12: the base chance steps at Strength 2, 4, 6 and 8.
	#[test]
	fn the_base_chance_follows_strength_in_steps() {
		let table: Vec<i32> = (0..=10).map(strength_base_chance).collect();
		assert_eq!(table, [1, 1, 4, 4, 6, 6, 10, 10, 20, 20, 20]);
	}

	// spec: WI12: a perma-locked window fails at the first finished attempt and draws nothing.
	#[test]
	fn an_attempt_at_a_perma_locked_window_fails_without_a_draw() {
		let perma = WindowState {
			permanently_locked: true,
			..WindowState::default()
		};
		let mut draws = 0;
		let result = attempt(&perma, 5, false, |_| {
			draws += 1;
			true
		});
		assert_eq!((result, draws), (Attempt::Fails, 0));
	}

	// spec: WI12: the break is drawn first, then the opening.
	#[test]
	fn the_break_is_drawn_before_the_opening() {
		assert_eq!(attempt(&locked(), 5, false, |_| true), Attempt::LockBreaks);
		let mut asked = Vec::new();
		let result = attempt(&locked(), 5, false, |probability| {
			asked.push(probability);
			asked.len() == 2
		});
		assert_eq!(result, Attempt::Opens);
		assert_eq!(asked, [0.10, 0.07]);
		assert_eq!(attempt(&locked(), 5, false, |_| false), Attempt::Struggles);
		let mut burglar = Vec::new();
		attempt(&locked(), 9, true, |probability| {
			burglar.push(probability);
			false
		});
		assert_eq!(burglar, [0.05, 0.21]);
	}

	// spec: WI12 (statistical): at Strength 5 an attempt breaks the lock in 10 percent, opens in 7 percent of the rest and goes on in the others.
	#[test]
	fn the_attempts_come_out_in_the_stated_proportions() {
		let mut rng = WorldRng::for_stream(7, 1);
		let trials = 200_000;
		let (mut breaks, mut opens) = (0, 0);
		for _ in 0..trials {
			match attempt(&locked(), 5, false, |p| rng.chance(p)) {
				Attempt::LockBreaks => breaks += 1,
				Attempt::Opens => opens += 1,
				_ => {}
			}
		}
		let broke = f64::from(breaks) / f64::from(trials);
		let opened = f64::from(opens) / f64::from(trials);
		assert!((broke - 0.10).abs() < 0.005, "breaks {broke}");
		assert!((opened - 0.9 * 0.07).abs() < 0.005, "opens {opened}");
	}

	// spec: WI12: 0.6 a press, 1.5 a second, smashed above 5: nine quick presses smash the window, eight do not, and a second of game time takes 1.5 off.
	#[test]
	fn nine_quick_presses_smash_the_window_and_eight_do_not() {
		let after = |presses: u32| {
			let mut panic = WindowPanic::default();
			for _ in 0..presses {
				panic.press();
			}
			panic
		};
		assert!(after(9).smashes());
		assert!(!after(8).smashes());
		let mut calmer = after(9);
		calmer.fall(1.0);
		assert!(!calmer.smashes());
		let mut empty = WindowPanic::default();
		empty.fall(10.0);
		assert_eq!(empty.value, 0.0);
	}

	// spec: WI12: only a key that went down is a press; the press that began the state and a key held down are not.
	#[test]
	fn a_press_is_a_key_that_went_down_since_the_update_before() {
		let mut panic = WindowPanic::starting(true);
		for _ in 0..10 {
			panic.update(true, 0.0);
		}
		assert_eq!(panic.value, 0.0, "a key held down presses nothing");
		panic.update(false, 0.0);
		panic.update(true, 0.0);
		assert_eq!(panic.value, PANIC_PER_PRESS);
	}
}
