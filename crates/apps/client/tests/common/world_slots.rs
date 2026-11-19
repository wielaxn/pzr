//! A limit on the games that are built at once in one test process.
//!
//! A test that starts a whole game holds a built world, and the test harness runs as many tests side by side as the machine has threads; a
//! run under the memory cap of the agents (6 GB) is killed with no result line when too many worlds are alive at once. A test file gives its
//! own limit (the number that fits in the cap) and every test takes a slot before it builds a world and keeps it until its game is dropped.
//!
//! Included by the test file as `#[path = "common/world_slots.rs"] mod world_slots;`.
#![allow(dead_code)] // each test file uses the helper

use std::sync::{Condvar, Mutex};

pub struct WorldSlots {
	limit: usize,
	taken: Mutex<usize>,
	freed: Condvar,
}

/// One slot, given back when it is dropped.
pub struct WorldSlot {
	slots: &'static WorldSlots,
}

impl WorldSlots {
	pub const fn new(limit: usize) -> WorldSlots {
		WorldSlots {
			limit,
			taken: Mutex::new(0),
			freed: Condvar::new(),
		}
	}

	/// Waits until fewer than the limit are taken, then takes one.
	pub fn take(&'static self) -> WorldSlot {
		let mut taken = self.taken.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
		while *taken >= self.limit {
			taken = self.freed.wait(taken).unwrap_or_else(|poisoned| poisoned.into_inner());
		}
		*taken += 1;
		WorldSlot {
			slots: self,
		}
	}
}

impl Drop for WorldSlot {
	fn drop(&mut self) {
		let mut taken = self.slots.taken.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
		*taken -= 1;
		self.slots.freed.notify_one();
	}
}
