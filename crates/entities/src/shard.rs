//! Shards: independent stores that together hold the entities.
//!
//! The baseline has exactly one shard, [`ShardId::MAIN`]. Region-parallel simulation (the `pz-ext-parallel`
//! extension, [architecture](../../../docs/design/architecture.md)) would give each region its own shard so that a
//! worker owns a whole store while it runs. A shard is an implementation detail of where an entity lives: a handle
//! never names one, because an entity can move to another shard and its handle must stay right
//! ([`Entities::migrate`](crate::Entities::migrate)).

/// Which store an entity lives in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ShardId(pub u16);

impl ShardId {
	/// The only shard of the baseline, and the one every id-based method of
	/// [`Entities`](crate::Entities) addresses.
	pub const MAIN: ShardId = ShardId(0);

	pub(crate) fn index(self) -> usize {
		usize::from(self.0)
	}
}
