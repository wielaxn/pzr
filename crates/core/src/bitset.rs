//! Partial Rust port of the author's own engine (C++).
//!
//! A growable bit set over dense ids.

#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub struct BitSet {
	words: Vec<u64>,
}

impl BitSet {
	pub fn insert(
		&mut self,
		i: u32,
	) {
		let w = i as usize / 64;
		if self.words.len() <= w {
			self.words.resize(w + 1, 0);
		}
		self.words[w] |= 1 << (i % 64);
	}

	pub fn intersects(
		&self,
		other: &BitSet,
	) -> bool {
		self.words.iter().zip(&other.words).any(|(a, b)| a & b != 0)
	}

	pub fn union_with(
		&mut self,
		other: &BitSet,
	) {
		if self.words.len() < other.words.len() {
			self.words.resize(other.words.len(), 0);
		}
		for (a, b) in self.words.iter_mut().zip(&other.words) {
			*a |= b;
		}
	}
}
