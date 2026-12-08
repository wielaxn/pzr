//! The keys the host holds down for the local player.

use crate::logic::keys::MoveKeys;

/// What the local player's keys are doing. The host (the client) sets it before it runs the ticks owed; the player's input system reads it
/// each tick and takes the sneak presses.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PlayerKeys {
	pub moves: MoveKeys,
	/// The run key is down.
	pub run: bool,
	/// The sprint key is down.
	pub sprint: bool,
	/// How many times the run key and the sprint key went down since the last tick: a press switches the gait on when its toggle option is
	/// on (PL-I4), and two presses are a double tap; a tap that is up again at the tick counts.
	pub run_presses: u32,
	pub sprint_presses: u32,
	/// The sneak key is down.
	pub sneak: bool,
	/// How many times the sneak key went down since the last tick. Each press flips the sneaking flag (PL-I3), unless the sneak key is a
	/// hold (setting `toggle-to-sneak` off).
	pub sneak_presses: u32,
	/// The interact key is down (default E): the sampler of `player_interact` reads it once an update.
	pub interact: bool,
	/// The shift key is down while the interact key is: the door results become curtain results.
	pub interact_shift: bool,
	/// The attack button (the left mouse button) is down. The animation plugin reads it as a state at each update: while the player's aim state is on
	/// and no attack or melee delay is running, a button that is down swings (player-combat PA1, weapon-melee PB1).
	pub attack_held: bool,
	/// How many times the shove key (the stock's melee key, space) went down since the animation plugin last took the count: each is a press of a
	/// shove, or of a stomp at a zombie on the floor (player-combat PA1, PA3).
	pub shove_presses: u32,
}
