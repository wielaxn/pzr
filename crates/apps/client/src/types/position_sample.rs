//! What the position log notes of the player at one update.

use pz_collision::{Blocker, CollidedSides};

/// The movement keys the update ran with.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct KeysHeld {
	pub forward: bool,
	pub left: bool,
	pub backward: bool,
	pub right: bool,
	pub run: bool,
	pub sprint: bool,
	pub sneaking: bool,
	/// The attack button (the left mouse button) is down.
	pub attack: bool,
}

/// The eight neighbours of a square, named by the compass (north is towards smaller y).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Neighbour {
	North,
	South,
	West,
	East,
	NorthEast,
	SouthEast,
	SouthWest,
	NorthWest,
}

impl Neighbour {
	/// The four that share an edge with the square, then the four that touch a corner.
	pub const ALL: [Neighbour; 8] = [
		Neighbour::North,
		Neighbour::South,
		Neighbour::West,
		Neighbour::East,
		Neighbour::NorthEast,
		Neighbour::SouthEast,
		Neighbour::SouthWest,
		Neighbour::NorthWest,
	];

	/// The step from a square to this neighbour, east and south.
	pub fn step(self) -> (i32, i32) {
		match self {
			Neighbour::North => (0, -1),
			Neighbour::South => (0, 1),
			Neighbour::West => (-1, 0),
			Neighbour::East => (1, 0),
			Neighbour::NorthEast => (1, -1),
			Neighbour::SouthEast => (1, 1),
			Neighbour::SouthWest => (-1, 1),
			Neighbour::NorthWest => (-1, -1),
		}
	}

	/// The short name the log uses: `N`, `S`, `W`, `E`, `NE`, `SE`, `SW`, `NW`.
	pub fn name(self) -> &'static str {
		match self {
			Neighbour::North => "N",
			Neighbour::South => "S",
			Neighbour::West => "W",
			Neighbour::East => "E",
			Neighbour::NorthEast => "NE",
			Neighbour::SouthEast => "SE",
			Neighbour::SouthWest => "SW",
			Neighbour::NorthWest => "NW",
		}
	}

	/// Whether the neighbour shares an edge with the square (a side, not a corner).
	pub fn is_side(self) -> bool {
		matches!(self, Neighbour::North | Neighbour::South | Neighbour::West | Neighbour::East)
	}
}

/// A move from the player's square to one neighbour that the squares forbid.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlockedMove {
	pub towards: Neighbour,
	pub blocker: Blocker,
	/// For a side: how far the player's centre is from that edge of its square, in squares. Zero for a corner.
	pub gap: f64,
}

/// What the animation plugin says the player is playing.
#[derive(Debug, Clone, PartialEq)]
pub struct AnimationFacts {
	pub state: String,
	/// The child states of the action state machine, in the order of its list (the attack's state is one of them while a swing plays).
	pub children: Vec<String>,
	/// The melee delay left after an attack, in the units of the attack nodes' `SetMeleeDelay` (it falls 0.5 an update).
	pub melee_delay: f32,
	pub node: Option<String>,
	pub node_speed: Option<f32>,
	/// Where the step's speed comes from: `clips` (the root motion of the playing clips) or `fitted` (the fitted lines).
	pub speed_source: &'static str,
	/// Every layer of the animator with its live nodes and their tracks (the stock's tracks are logged the same way).
	pub layers: Vec<LayerFacts>,
	/// The movement the clips gave this update in the clip's frame (side, forward) in tiles, and the turn they gave in radians.
	pub root_motion: Option<([f32; 2], f32)>,
	/// The animation variables the harness compares, by name, as text; a variable never set is left out.
	pub variables: Vec<(&'static str, String)>,
}

/// One layer of the animator: the state it plays and its live nodes.
#[derive(Debug, Clone, PartialEq)]
pub struct LayerFacts {
	pub state: Option<String>,
	pub nodes: Vec<NodeFacts>,
}

/// A live node: its weight now, whether it is fading out, the speed it plays at, and its tracks.
#[derive(Debug, Clone, PartialEq)]
pub struct NodeFacts {
	pub name: String,
	pub weight: f32,
	pub leaving: bool,
	pub speed: f32,
	pub tracks: Vec<TrackFacts>,
}

/// A clip playing in a node: its time in seconds and its share of the node's weight.
#[derive(Debug, Clone, PartialEq)]
pub struct TrackFacts {
	pub clip: String,
	pub time: f32,
	pub share: f32,
}

/// The player at one update, as the position log notes it.
#[derive(Debug, Clone, PartialEq)]
pub struct PositionSample {
	/// The update's number: the count of updates run, this one included.
	pub update: u64,
	pub keys: KeysHeld,
	/// `walk`, `run` or `sprint` while the player moves in a gait; `None` standing.
	pub gait: Option<&'static str>,
	/// The simulated place: east, south, level.
	pub place: (f64, f64, i32),
	/// The way the player faces and the angle of its body, in radians (east 0, south a quarter turn).
	pub facing: f64,
	pub body_angle: f64,
	/// Squares a second the player moved at over this update, and the speed the step asked for (`None` when it asked for none).
	pub speed: f64,
	pub wanted_speed: Option<f64>,
	/// The sides this update's step was blocked on, and what blocked the first.
	pub collided: CollidedSides,
	pub blocker: Option<Blocker>,
	/// The square the player stands on.
	pub square: (i32, i32),
	/// The moves to the eight neighbours that are forbidden (the others are free).
	pub blocked: Vec<BlockedMove>,
	/// The room of the square, when the square is in one.
	pub room: Option<String>,
	pub animation: Option<AnimationFacts>,
}

/// What the frame that ran an update adds to its line: when it was, and what the picture of it drew.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameNote {
	/// Milliseconds of real time since the run started.
	pub wall_ms: u64,
	/// The number of the frame (the first is 1).
	pub frame: u64,
	/// The place the picture of the frame draws the player at (east, south, level) and the facing it draws; only the frame's last update
	/// has them, because the picture shows the frame's end.
	pub drawn: Option<([f64; 3], f64)>,
	/// The camera: where the picture is centred, the pan in pixels, the zoom.
	pub camera_centre: (f64, f64),
	pub camera_pan: (i32, i32),
	pub zoom: f32,
	/// The aim input is held.
	pub aiming: bool,
}
