//! What Continue reads of a world's folder (spec/sim/live-start.md LS29): the sandbox options, the clock, the played character's row and the floor items.

use std::fs;
use std::path::Path;

use pz_save::database::{LOCAL_PLAYER_ID, LocalPlayerRow, read_local_players};
use pz_save::world::ClockRecord;

use super::files::{CLOCK_FILE, PLAYERS_FILE, SANDBOX_FILE};
use super::floor::FLOOR_ITEMS_FILE;

/// The parts of a folder this build reads; a part the folder lacks or that cannot be read is none.
pub struct SavedWorld {
	pub sandbox: Option<Vec<u8>>,
	pub clock: Option<ClockRecord>,
	/// The living local player's row.
	pub player: Option<LocalPlayerRow>,
	pub floor_items: Option<Vec<u8>>,
}

/// Reads what the folder holds.
pub fn read_world(folder: &Path) -> SavedWorld {
	SavedWorld {
		sandbox: fs::read(folder.join(SANDBOX_FILE)).ok(),
		clock: fs::read(folder.join(CLOCK_FILE)).ok().and_then(|bytes| ClockRecord::decode(&bytes).ok()),
		player: living_player(folder),
		floor_items: fs::read(folder.join(FLOOR_ITEMS_FILE)).ok(),
	}
}

/// The row of local player 1 when it is alive: a missing or dead one makes the screens run again for a new character (LS29).
fn living_player(folder: &Path) -> Option<LocalPlayerRow> {
	read_local_players(&folder.join(PLAYERS_FILE))
		.ok()?
		.into_iter()
		.find(|row| row.id == LOCAL_PLAYER_ID && !row.is_dead)
}
