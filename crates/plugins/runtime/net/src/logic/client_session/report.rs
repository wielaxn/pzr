//! What a host that simulates its own player tells the session about it: where the player stands and how it moves.
//!
//! Without a report the session walks its player itself, in a straight line to a target (a bot). With one, the host's simulation is the
//! truth (the client owns its player's place in a multiplayer game, spec simulation-ownership P1) and the session only sends it: the
//! player update, and the state packets when the player starts or stops moving.

/// One report of the host's player.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlayerReport {
	/// Tile place.
	pub x: f64,
	pub y: f64,
	/// Floor.
	pub z: f64,
	/// The way the player faces, in radians of the direction `(east, south)`.
	pub facing: f64,
	/// The way it travels, in radians; unused while standing.
	pub move_direction: f64,
	/// Whether the player moves this update.
	pub moving: bool,
	/// How fast it moved, in tiles a second (the "speed" field of the player update; the server measures its own).
	pub speed: f64,
	/// The state parameters of the movement state: running, sprinting.
	pub running: bool,
	pub sprinting: bool,
	/// The walk speed animation variable (0.8 for a shod player) and the walk injury, which the update carries while moving.
	pub walk_speed_variable: f32,
	pub walk_injury: f32,
}

impl PlayerReport {
	/// Standing at a place.
	pub fn standing_at(
		x: f64,
		y: f64,
		z: f64,
		facing: f64,
	) -> PlayerReport {
		PlayerReport {
			x,
			y,
			z,
			facing,
			move_direction: 0.0,
			moving: false,
			speed: 0.0,
			running: false,
			sprinting: false,
			walk_speed_variable: 0.0,
			walk_injury: 0.0,
		}
	}
}
