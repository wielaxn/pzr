//! The last lines in memory, for a crash report (task L8): kept even when no file is written.

use std::collections::VecDeque;
use std::sync::Mutex;

use crate::level::Level;

/// A bounded list of the newest lines.
#[derive(Debug)]
pub struct RingBuffer {
	capacity: usize,
	level: Level,
	lines: Mutex<VecDeque<String>>,
}

impl RingBuffer {
	/// A ring of at most `capacity` lines that takes calls up to `level`.
	pub fn new(capacity: usize, level: Level) -> RingBuffer {
		RingBuffer {
			capacity,
			level,
			lines: Mutex::new(VecDeque::with_capacity(capacity)),
		}
	}

	/// The most verbose level the ring takes.
	pub fn level(&self) -> Level {
		self.level
	}

	/// Adds a line, dropping the oldest when the ring is full.
	pub fn push(&self, line: String) {
		let mut lines = self.lines.lock().unwrap_or_else(|e| e.into_inner());
		if lines.len() == self.capacity {
			lines.pop_front();
		}
		lines.push_back(line);
	}

	/// The lines now, oldest first.
	pub fn snapshot(&self) -> Vec<String> {
		self.lines
			.lock()
			.unwrap_or_else(|e| e.into_inner())
			.iter()
			.cloned()
			.collect()
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_newest_lines_are_kept() {
		let ring = RingBuffer::new(3, Level::Debug);
		for n in 0..5 {
			ring.push(format!("line {n}"));
		}
		assert_eq!(ring.snapshot(), ["line 2", "line 3", "line 4"]);
	}
}
