//! Rust port of eldritch engine (C++) by its author, Apache-2.0. Throwaway spike, not the core.
//!
//! A growable bit set over dense ids.

#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub struct BitSet {
	words: Vec<u64>,
}

impl BitSet {
	pub fn insert(&mut self, i: u32) {
		let w = i as usize / 64;
		if self.words.len() <= w {
			self.words.resize(w + 1, 0);
		}
		self.words[w] |= 1 << (i % 64);
	}

	pub fn contains(&self, i: u32) -> bool {
		self.words
			.get(i as usize / 64)
			.is_some_and(|w| w >> (i % 64) & 1 == 1)
	}

	pub fn is_empty(&self) -> bool {
		self.words.iter().all(|&w| w == 0)
	}

	pub fn intersects(&self, other: &BitSet) -> bool {
		self.words.iter().zip(&other.words).any(|(a, b)| a & b != 0)
	}

	pub fn union_with(&mut self, other: &BitSet) {
		if self.words.len() < other.words.len() {
			self.words.resize(other.words.len(), 0);
		}
		for (a, b) in self.words.iter_mut().zip(&other.words) {
			*a |= b;
		}
	}

	/// The set bits, ascending.
	pub fn iter(&self) -> impl Iterator<Item = u32> + '_ {
		self.words.iter().enumerate().flat_map(|(w, &bits)| {
			let mut bits = bits;
			std::iter::from_fn(move || {
				if bits == 0 {
					return None;
				}
				let b = bits.trailing_zeros();
				bits &= bits - 1;
				Some(w as u32 * 64 + b)
			})
		})
	}
}

impl FromIterator<u32> for BitSet {
	fn from_iter<T: IntoIterator<Item = u32>>(iter: T) -> Self {
		let mut s = BitSet::default();
		for i in iter {
			s.insert(i);
		}
		s
	}
}
