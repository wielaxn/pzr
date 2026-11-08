//! Which chunks changed since the net layer last looked: the rule behind the net layer's reading of the world's change data.

use std::collections::BTreeMap;

/// A chunk's place in the world, as the world plugin names it.
pub type ChunkPos = (i32, i32);

/// The chunks in `loaded` (each with the revision the world gives it now) whose revision differs from the one in `known`, in the order
/// given. A chunk the net layer has not seen counts as changed; a chunk that is no longer loaded is not reported.
pub fn changed_since(
	known: &BTreeMap<ChunkPos, u32>,
	loaded: impl Iterator<Item = (ChunkPos, u32)>,
) -> Vec<(ChunkPos, u32)> {
	loaded.filter(|(pos, revision)| known.get(pos) != Some(revision)).collect()
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_chunk_never_seen_is_changed() {
		let changed = changed_since(&BTreeMap::new(), [((0, 0), 1)].into_iter());
		assert_eq!(changed, vec![((0, 0), 1)]);
	}

	#[test]
	fn a_chunk_with_the_known_revision_is_not() {
		let known = BTreeMap::from([((0, 0), 4)]);
		assert!(changed_since(&known, [((0, 0), 4)].into_iter()).is_empty());
	}

	#[test]
	fn a_new_revision_is_a_change() {
		let known = BTreeMap::from([((0, 0), 4), ((1, 0), 2)]);
		let changed = changed_since(&known, [((0, 0), 5), ((1, 0), 2)].into_iter());
		assert_eq!(changed, vec![((0, 0), 5)]);
	}
}
