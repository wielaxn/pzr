//! The cut-away facts of squares kept from picture to picture.
//!
//! Working out a square's facts (its walls, room and building) reads its objects and tile definitions; for the cut-away map of a
//! window that is tens of thousands of squares per picture, and while a camera pans almost all of them are the same as in the last
//! picture. The facts are kept per chunk with the chunk's revision (`ChunkRef::revision`), so a chunk that is edited is read again; a
//! picture's map of squares is the list of the chunks that cover its area.

use std::sync::Arc;
use std::sync::Mutex;

use pz_world::{ChunkPos, SquarePos, WorldView};

use super::contents::SquareContents;
use super::cutaway::ChunkFacts;
use super::light_facts::LightFactsCache;
use super::neutral_lists::NeutralLists;
use super::sight_cache::SightSquareCache;
use crate::fast_hash::FastMap;

/// The facts of one chunk's squares, valid for one revision of the chunk.
struct CachedChunk {
	revision: u32,
	facts: Arc<ChunkFacts>,
}

/// The contents of one chunk's squares, valid for one revision of the chunk and one setting of the rule that decides how furniture is
/// ordered (it changes what a square's objects are).
struct CachedContents {
	revision: u32,
	translucent_objects_are_ordinary: bool,
	squares: FastMap<SquarePos, Option<Arc<SquareContents>>>,
}

/// Square facts by chunk.
#[derive(Default)]
pub struct SquareFactsCache {
	chunks: Mutex<FastMap<ChunkPos, CachedChunk>>,
	contents: Mutex<FastMap<ChunkPos, CachedContents>>,
	/// The squares as the line-of-sight rules read them.
	pub(super) sights: SightSquareCache,
	/// What the light rules read of each chunk.
	pub(super) light: LightFactsCache,
	/// The light of the lamps and lit rooms of each level, kept while its inputs are the same.
	pub(super) lamp_fields: super::lamp_field_cache::LampFieldCache,
	/// The lists of sprites the squares draw when no cut-away rule touches them.
	pub(super) lists: NeutralLists,
}

impl SquareFactsCache {
	/// The facts of the squares of a chunk: kept ones when the chunk is loaded and unchanged, else `make` reads them. A chunk that is not
	/// loaded has none and is never kept: it may be made later.
	pub fn chunk_facts(
		&self,
		view: &dyn WorldView,
		pos: ChunkPos,
		make: impl FnOnce() -> ChunkFacts,
	) -> Option<Arc<ChunkFacts>> {
		let revision = view.chunk(pos)?.revision();
		if let Some(kept) = self.chunks.lock().expect("one picture at a time").get(&pos)
			&& kept.revision == revision
		{
			return Some(kept.facts.clone());
		}
		let facts = Arc::new(make());
		self.chunks.lock().expect("one picture at a time").insert(
			pos,
			CachedChunk {
				revision,
				facts: facts.clone(),
			},
		);
		Some(facts)
	}

	/// The contents of a square (what its objects draw), kept like the facts. `make` reads them from the world.
	pub fn contents_of(
		&self,
		view: &dyn WorldView,
		pos: SquarePos,
		translucent_objects_are_ordinary: bool,
		make: impl FnOnce() -> Option<SquareContents>,
	) -> Option<Arc<SquareContents>> {
		let Some(chunk) = view.chunk(pos.chunk()) else {
			return make().map(Arc::new);
		};
		let revision = chunk.revision();
		if let Some(kept) = self.kept_contents(pos, revision, translucent_objects_are_ordinary) {
			return kept;
		}
		let made = make().map(Arc::new);
		let mut chunks = self.contents.lock().expect("one picture at a time");
		let cached = chunks.entry(pos.chunk()).or_insert_with(|| CachedContents {
			revision,
			translucent_objects_are_ordinary,
			squares: FastMap::default(),
		});
		if cached.revision != revision
			|| cached.translucent_objects_are_ordinary != translucent_objects_are_ordinary
		{
			cached.revision = revision;
			cached.translucent_objects_are_ordinary = translucent_objects_are_ordinary;
			cached.squares.clear();
		}
		cached.squares.insert(pos, made.clone());
		made
	}

	fn kept_contents(
		&self,
		pos: SquarePos,
		revision: u32,
		translucent_objects_are_ordinary: bool,
	) -> Option<Option<Arc<SquareContents>>> {
		let chunks = self.contents.lock().expect("one picture at a time");
		let cached = chunks.get(&pos.chunk())?;
		if cached.revision != revision
			|| cached.translucent_objects_are_ordinary != translucent_objects_are_ordinary
		{
			return None;
		}
		cached.squares.get(&pos).cloned()
	}
}

#[cfg(test)]
mod tests {
	use std::cell::Cell;

	use pz_world::FlatWorld;
	use pz_world::fake::{FlatObject, flat_catalog};

	use super::*;

	fn world() -> FlatWorld {
		FlatWorld::new(flat_catalog(&[("grass_0", &[], &[])]))
			.with_square((3, 3, 0), &[FlatObject::plain("grass_0")])
	}

	#[test]
	fn the_facts_of_a_loaded_chunk_are_read_once_and_a_chunk_that_is_not_loaded_is_never_kept() {
		let (world, cache, reads) = (world(), SquareFactsCache::default(), Cell::new(0));
		let read = || {
			reads.set(reads.get() + 1);
			ChunkFacts::default()
		};
		let loaded = SquarePos::new(3, 3, 0).chunk();
		assert!(cache.chunk_facts(&world, loaded, read).is_some());
		assert!(cache.chunk_facts(&world, loaded, read).is_some());
		assert_eq!(reads.get(), 1, "the second look is served from the cache");
		let far = SquarePos::new(300, 300, 0).chunk();
		assert!(cache.chunk_facts(&world, far, read).is_none());
		assert!(cache.chunk_facts(&world, far, read).is_none());
		assert_eq!(reads.get(), 1, "an unloaded chunk is not read at all");
	}
}
