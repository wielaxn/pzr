//! A harness's way to change the world of a game under the window: a file it drops asks the game to open the doors near the player, and the simulation
//! applies the change in its next update, so a window run can check that a change the simulation makes is drawn in the next picture.

use std::path::PathBuf;

use pz_world::{ObjectKind, SquarePos, WorldView};

/// The environment variable that names the file a harness drops to ask for the doors near the player to be opened.
// pzr:dev D293 a harness can ask a game to open the doors near the player by dropping the file named by PZR_GAME_DOOR_FILE; the stock has no such hook (its doors open by the player's own action, which this client does not have yet)
pub const DOOR_REQUEST_VARIABLE: &str = "PZR_GAME_DOOR_FILE";

/// How far from the player the doors are looked for, in squares.
pub const DOOR_SEARCH_RADIUS: i32 = 14;

/// The file a harness drops to ask for a door to be opened.
pub struct DoorRequestFile(PathBuf);

impl DoorRequestFile {
	/// The file the environment names, when it names one.
	pub fn from_environment() -> Option<DoorRequestFile> {
		std::env::var_os(DOOR_REQUEST_VARIABLE).map(|path| DoorRequestFile(PathBuf::from(path)))
	}

	/// Whether the harness dropped the file since the last call; the file is taken away.
	pub fn is_dropped(&self) -> bool {
		self.0.is_file() && std::fs::remove_file(&self.0).is_ok()
	}
}

/// The doors on `from`'s level within [`DOOR_SEARCH_RADIUS`] squares of it, nearest first: each one's square and its place in the square's list.
pub fn doors_near(
	world: &dyn WorldView,
	from: SquarePos,
) -> Vec<(SquarePos, usize)> {
	let mut found: Vec<(i32, SquarePos, usize)> = Vec::new();
	for y in from.y - DOOR_SEARCH_RADIUS..=from.y + DOOR_SEARCH_RADIUS {
		for x in from.x - DOOR_SEARCH_RADIUS..=from.x + DOOR_SEARCH_RADIUS {
			let pos = SquarePos::new(x, y, from.z);
			if let Some(index) = door_index(world, pos) {
				found.push(((x - from.x).pow(2) + (y - from.y).pow(2), pos, index));
			}
		}
	}
	found.sort_by_key(|&(distance, ..)| distance);
	found.into_iter().map(|(_, pos, index)| (pos, index)).collect()
}

/// The place of the first door in the square's list.
fn door_index(
	world: &dyn WorldView,
	pos: SquarePos,
) -> Option<usize> {
	let square = world.square(pos)?;
	(0..square.object_count())
		.find(|&index| square.object(index).is_some_and(|object| object.kind() == ObjectKind::Door))
}
