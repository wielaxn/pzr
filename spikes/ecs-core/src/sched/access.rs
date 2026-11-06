//! Rust port of eldritch engine (C++) by its author, Apache-2.0. Throwaway spike, not the core.
//!
//! What a system reads and writes, derived from its parameter types, and the conflict test.

use super::bitset::BitSet;
use crate::store::{ComponentId, QueryAccess};

/// One query's access with the filters that can make two queries disjoint.
#[derive(Clone, Default, Debug)]
pub struct QueryAcc {
	pub reads: BitSet,
	pub writes: BitSet,
	pub with: BitSet,
	pub without: BitSet,
}

impl From<&QueryAccess> for QueryAcc {
	fn from(q: &QueryAccess) -> Self {
		let ids = |v: &[ComponentId]| v.iter().map(|c| c.0).collect::<BitSet>();
		Self {
			reads: ids(&q.reads),
			writes: ids(&q.writes),
			with: ids(&q.with),
			without: ids(&q.without),
		}
	}
}

/// Everything a system touches. Component ids come from the store's registry; channel ids are shared by
/// resources and handoff slots (dense, registration order).
#[derive(Clone, Default, Debug)]
pub struct Access {
	pub queries: Vec<QueryAcc>,
	pub channel_reads: BitSet,
	pub channel_writes: BitSet,
	/// Union of the query reads and writes, for a quick first test.
	pub comp_reads: BitSet,
	pub comp_writes: BitSet,
	/// Gets the whole world: conflicts with everything.
	pub exclusive: bool,
}

impl Access {
	pub fn add_query(&mut self, q: QueryAcc) {
		self.comp_reads.union_with(&q.reads);
		self.comp_writes.union_with(&q.writes);
		self.queries.push(q);
	}

	pub fn read_channel(&mut self, id: u32) {
		self.channel_reads.insert(id);
	}

	pub fn write_channel(&mut self, id: u32) {
		self.channel_writes.insert(id);
	}

	/// Union with another access, for a plugin's per-stage summary.
	pub fn merge_summary(&mut self, other: &Access) {
		self.comp_reads.union_with(&other.comp_reads);
		self.comp_writes.union_with(&other.comp_writes);
		self.channel_reads.union_with(&other.channel_reads);
		self.channel_writes.union_with(&other.channel_writes);
		self.exclusive |= other.exclusive;
	}

	/// Cheap test on the unions only: false means the two certainly do not conflict.
	pub fn may_conflict(&self, other: &Access) -> bool {
		self.exclusive
			|| other.exclusive
			|| self.channel_writes.intersects(&other.channel_reads)
			|| self.channel_writes.intersects(&other.channel_writes)
			|| other.channel_writes.intersects(&self.channel_reads)
			|| self.comp_writes.intersects(&other.comp_reads)
			|| self.comp_writes.intersects(&other.comp_writes)
			|| other.comp_writes.intersects(&self.comp_reads)
	}
}

/// Two queries over the same component never see the same entity: one requires what the other excludes,
/// or each requires a different kind (every entity has exactly one kind component).
fn disjoint(a: &QueryAcc, b: &QueryAcc, kinds: &BitSet) -> bool {
	if a.with.intersects(&b.without) || b.with.intersects(&a.without) {
		return true;
	}
	let (mut ka, mut kb) = (BitSet::default(), BitSet::default());
	for k in kinds.iter() {
		if a.with.contains(k) {
			ka.insert(k);
		}
		if b.with.contains(k) {
			kb.insert(k);
		}
	}
	!ka.is_empty() && !kb.is_empty() && !ka.intersects(&kb)
}

fn queries_conflict(a: &QueryAcc, b: &QueryAcc, kinds: &BitSet) -> bool {
	let overlap = a.writes.intersects(&b.reads)
		|| a.writes.intersects(&b.writes)
		|| b.writes.intersects(&a.reads);
	overlap && !disjoint(a, b, kinds)
}

/// Must these two systems keep the order of the reference run?
pub fn conflicts(a: &Access, b: &Access, kinds: &BitSet) -> bool {
	if a.exclusive || b.exclusive {
		return true;
	}
	if a.channel_writes.intersects(&b.channel_reads)
		|| a.channel_writes.intersects(&b.channel_writes)
		|| b.channel_writes.intersects(&a.channel_reads)
	{
		return true;
	}
	if !(a.comp_writes.intersects(&b.comp_reads)
		|| a.comp_writes.intersects(&b.comp_writes)
		|| b.comp_writes.intersects(&a.comp_reads))
	{
		return false;
	}
	a.queries
		.iter()
		.any(|qa| b.queries.iter().any(|qb| queries_conflict(qa, qb, kinds)))
}
