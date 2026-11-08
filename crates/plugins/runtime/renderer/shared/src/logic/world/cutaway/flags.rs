//! The cut flags of the squares: bit 1 the north wall is cut, bit 2 the west wall is cut (cutaway.md Terms).

use crate::fast_hash::FastMap;

use super::squares::Place;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CutFlags {
	flags: FastMap<Place, u8>,
}

impl CutFlags {
	/// Sets bits on a square.
	pub fn add(
		&mut self,
		place: Place,
		bits: u8,
	) {
		*self.flags.entry(place).or_insert(0) |= bits;
	}

	/// Sets all the bits of another set.
	pub fn merge(
		&mut self,
		other: CutFlags,
	) {
		for (place, bits) in other.flags {
			self.add(place, bits);
		}
	}

	/// The bits of a square, 0 when it has none.
	pub fn of(
		&self,
		x: i32,
		y: i32,
		z: i32,
	) -> u8 {
		self.flags.get(&(x, y, z)).copied().unwrap_or(0)
	}

	pub fn len(&self) -> usize {
		self.flags.len()
	}

	pub fn is_empty(&self) -> bool {
		self.flags.is_empty()
	}

	/// The squares that have flags, with them.
	pub fn iter(&self) -> impl Iterator<Item = (Place, u8)> + '_ {
		self.flags.iter().map(|(place, bits)| (*place, *bits))
	}

	/// Keeps only the squares `keep` accepts.
	pub fn retain(
		&mut self,
		mut keep: impl FnMut(Place) -> bool,
	) {
		self.flags.retain(|place, _| keep(*place));
	}
}
