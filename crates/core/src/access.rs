//! Partial Rust port of the author's own engine (C++).
//!
//! What a system reads and writes, derived from its parameter types, and the conflict test. A component or a
//! channel (a resource or a handoff slot) is a dense id; two systems conflict when one writes what the other
//! reads or writes.

use crate::bitset::BitSet;

#[derive(Clone, Default, Debug)]
pub struct Access {
	component_reads: BitSet,
	component_writes: BitSet,
	channel_reads: BitSet,
	channel_writes: BitSet,
	exclusive: bool,
}

impl Access {
	/// The access of an exclusive system: it conflicts with every system, so it runs alone.
	pub fn exclusive() -> Self {
		Self {
			exclusive: true,
			..Self::default()
		}
	}

	pub fn is_exclusive(&self) -> bool {
		self.exclusive
	}

	pub fn read_component(
		&mut self,
		id: u32,
	) {
		self.component_reads.insert(id);
	}

	pub fn write_component(
		&mut self,
		id: u32,
	) {
		self.component_writes.insert(id);
	}

	pub fn read_channel(
		&mut self,
		id: u32,
	) {
		self.channel_reads.insert(id);
	}

	pub fn write_channel(
		&mut self,
		id: u32,
	) {
		self.channel_writes.insert(id);
	}

	/// Union with another access: a plugin's summary of one stage.
	pub(crate) fn merge_summary(
		&mut self,
		other: &Access,
	) {
		self.component_reads.union_with(&other.component_reads);
		self.component_writes.union_with(&other.component_writes);
		self.channel_reads.union_with(&other.channel_reads);
		self.channel_writes.union_with(&other.channel_writes);
		self.exclusive |= other.exclusive;
	}

	/// Must these two keep the order of the reference run? One writes what the other reads or writes.
	pub fn conflicts(
		&self,
		other: &Access,
	) -> bool {
		self.exclusive
			|| other.exclusive
			|| pair_conflicts(
				&self.component_reads,
				&self.component_writes,
				&other.component_reads,
				&other.component_writes,
			)
			|| pair_conflicts(
				&self.channel_reads,
				&self.channel_writes,
				&other.channel_reads,
				&other.channel_writes,
			)
	}
}

fn pair_conflicts(
	a_reads: &BitSet,
	a_writes: &BitSet,
	b_reads: &BitSet,
	b_writes: &BitSet,
) -> bool {
	a_writes.intersects(b_reads) || a_writes.intersects(b_writes) || b_writes.intersects(a_reads)
}
