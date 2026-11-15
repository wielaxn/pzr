//! What the Lua asked of the client's state machine during a frame, for the machine to carry out at the right point of the frame (spec/ui/boot-and-flow.md
//! B10, B11, B24, B25, B14b): a forced change of screen, leaving the game, quitting, and a reset of the Lua world.

use std::cell::{Cell, RefCell};

use super::screen_kind::ScreenKind;

/// A reset of the Lua world the Lua asked for: the active mods to activate, as the id of their list, and the reason `OnResetLua` carries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LuaReset {
	pub reason: String,
	/// Whether the main menu's next update runs it (`DelayResetLua`) and not the next frame (`ResetLua`).
	pub delayed: bool,
}

/// The requests of the Lua and the flags the game speed and the game screen answer from.
#[derive(Debug)]
pub struct FlowRequests {
	/// The screen `forceChangeState` named: the machine leaves the current screen and enters this one at its next update (B11).
	pub forced: Cell<Option<ScreenKind>>,
	/// `getCore():exitToMenu()` in a game (B24).
	pub exit_to_menu: Cell<bool>,
	/// `getCore():quit()`: at the main menu the options are saved and the process ends; in a game it leaves like `exitToMenu()` (B24).
	pub quit: Cell<bool>,
	/// `getCore():quitToDesktop()`: the window's close flag (B24).
	pub quit_to_desktop: Cell<bool>,
	/// The reset of the Lua world that waits to run.
	pub reset: RefCell<Option<LuaReset>>,
	/// Whether the game screen is the current one (`isIngameState()`).
	pub in_game: Cell<bool>,
	/// The speed of the game: none until the speed control of a started game exists (B7).
	pub game_speed: Cell<Option<i32>>,
	/// What the speed control scales the clock and every rate by now: 1, or 5, 20 and 40 after the faster buttons (spec/sim/live-start.md LS24).
	pub speed_factor: Cell<f64>,
	/// The speed the game ran at before it was paused: the speed a resume goes back to.
	pub remembered_speed: Cell<i32>,
	/// Whether a simulation runs the game's updates (the program that owns the window attached one): the machine then fires no update event of its
	/// own and only carries out the exit sequence.
	pub world_runs_updates: Cell<bool>,
}

impl Default for FlowRequests {
	fn default() -> FlowRequests {
		FlowRequests {
			forced: Cell::default(),
			exit_to_menu: Cell::default(),
			quit: Cell::default(),
			quit_to_desktop: Cell::default(),
			reset: RefCell::default(),
			in_game: Cell::default(),
			game_speed: Cell::default(),
			speed_factor: Cell::new(NORMAL_SPEED_FACTOR),
			remembered_speed: Cell::new(NORMAL_SPEED),
			world_runs_updates: Cell::default(),
		}
	}
}

/// The speed a game starts at and the factor that goes with it.
pub const NORMAL_SPEED: i32 = 1;
pub const NORMAL_SPEED_FACTOR: f64 = 1.0;

impl FlowRequests {
	/// Takes the forced screen, once.
	pub fn take_forced(&self) -> Option<ScreenKind> {
		self.forced.take()
	}

	/// Takes the waiting reset when it is the kind (`delayed`) the caller runs now.
	pub fn take_reset(
		&self,
		delayed: bool,
	) -> Option<LuaReset> {
		let mut pending = self.reset.borrow_mut();
		if pending.as_ref().is_some_and(|reset| reset.delayed == delayed) {
			return pending.take();
		}
		None
	}

	/// Whether the game is paused: the speed control is at speed 0 (B7).
	pub fn is_paused(&self) -> bool {
		self.game_speed.get() == Some(0)
	}
}
