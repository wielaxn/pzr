//! The world as the tick loop holds it: readable by every phase and changed at the phase boundary.

use crate::types::Entities;

use super::{AppliedEdits, ChangeLog, WorldCommands};
use crate::view::{ChunkPos, WorldView};

/// A world that applies recorded edits. Phases see it as `&dyn WorldView` (shareable between workers, hence `Sync`); only the
/// boundary between phases holds it exclusively.
pub trait EditableWorld: WorldView + Sync {
	/// Applies the recorded edits in order and empties the list. Promotion and removal reach into `entities`.
	fn apply(
		&mut self,
		commands: &mut WorldCommands,
		entities: &mut Entities,
	) -> AppliedEdits;

	/// Hands over the log of changes since the last call.
	fn take_changes(&mut self) -> ChangeLog;

	/// Says the chunk was written to the save: it is no longer dirty. False when it is not loaded. Its revision stays, so a cache keyed
	/// on it is not made again.
	fn mark_chunk_saved(
		&mut self,
		pos: ChunkPos,
	) -> bool;
}
