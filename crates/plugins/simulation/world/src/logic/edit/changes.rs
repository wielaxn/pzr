//! What changed in the world, in the order it changed: the revision that counts edits and the log that lists the squares.

use std::collections::HashSet;

use crate::view::{RoomId, SquarePos, WorldRevision};

/// What an edit did to a square.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeKind {
	/// The square began to exist.
	SquareMade,
	/// An object came, went, showed another sprite or got another attached sprite.
	ObjectsChanged,
	/// An object was tied to an entity (nothing a reader sees of it changed).
	ObjectPromoted,
	/// The state of an object (a door's open flag) changed.
	StateChanged,
}

/// One change of one square.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Change {
	/// The world revision this change brought about.
	pub revision: WorldRevision,
	pub pos: SquarePos,
	pub kind: ChangeKind,
}

/// The changes made since the log was last taken, oldest first. Replication, light and sound propagation read it; a picture needs
/// only the chunk's revision.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChangeLog {
	changes: Vec<Change>,
}

impl ChangeLog {
	pub fn len(&self) -> usize {
		self.changes.len()
	}

	pub fn is_empty(&self) -> bool {
		self.changes.is_empty()
	}

	pub fn iter(&self) -> std::slice::Iter<'_, Change> {
		self.changes.iter()
	}

	/// The squares that changed, each once, in position order.
	pub fn squares(&self) -> Vec<SquarePos> {
		let mut squares: Vec<SquarePos> = self.changes.iter().map(|change| change.pos).collect();
		squares.sort_unstable();
		squares.dedup();
		squares
	}
}

impl<'a> IntoIterator for &'a ChangeLog {
	type Item = &'a Change;
	type IntoIter = std::slice::Iter<'a, Change>;

	fn into_iter(self) -> Self::IntoIter {
		self.changes.iter()
	}
}

/// The world's revision, the log of changes since it was last taken, and the rooms whose roof floors have been added. A world holds one
/// and every edit goes through it.
#[derive(Debug, Default)]
pub(crate) struct EditTrail {
	revision: WorldRevision,
	log: ChangeLog,
	roof_fixed: HashSet<RoomId>,
}

impl EditTrail {
	pub(crate) fn revision(&self) -> WorldRevision {
		self.revision
	}

	/// Whether the room has had its roof floors added (cutaway.md C31).
	pub(crate) fn roof_is_fixed(
		&self,
		room: RoomId,
	) -> bool {
		self.roof_fixed.contains(&room)
	}

	/// Marks the room as having had its roof floors added.
	pub(crate) fn mark_roof_fixed(
		&mut self,
		room: RoomId,
	) {
		self.roof_fixed.insert(room);
	}

	/// Counts one edit and logs it.
	pub(crate) fn record(
		&mut self,
		pos: SquarePos,
		kind: ChangeKind,
	) {
		self.revision.0 += 1;
		self.log.changes.push(Change {
			revision: self.revision,
			pos,
			kind,
		});
	}

	/// Counts a change of the world that no square shows (a world built by hand gets its squares this way).
	#[cfg(any(test, feature = "testing"))]
	pub(crate) fn count_without_log(&mut self) {
		self.revision.0 += 1;
	}

	/// Hands over the log and starts an empty one. The revision goes on counting.
	pub(crate) fn take_log(&mut self) -> ChangeLog {
		std::mem::take(&mut self.log)
	}
}
