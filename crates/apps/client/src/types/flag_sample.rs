//! What the flag log notes of the played character's view at one update.

/// The flags and the memory of one square.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SquareFlags {
	pub can_see: bool,
	pub could_see: bool,
	pub seen: bool,
}

/// The squares the flag log writes: a box of the level the player stands on, corners included.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlagBox {
	pub x0: i32,
	pub y0: i32,
	pub x1: i32,
	pub y1: i32,
	pub level: i32,
}

impl FlagBox {
	/// How many squares the box holds.
	pub fn square_count(&self) -> usize {
		((self.x1 - self.x0 + 1) * (self.y1 - self.y0 + 1)).max(0) as usize
	}

	/// The squares of the box, row by row from the north-west corner (the order of the log's `box` text).
	pub fn squares(&self) -> impl Iterator<Item = (i32, i32)> + '_ {
		(self.y0..=self.y1).flat_map(move |y| (self.x0..=self.x1).map(move |x| (x, y)))
	}
}

/// The played character and its flags after one update.
#[derive(Debug, Clone, PartialEq)]
pub struct FlagSample {
	/// The update's number in the position log (the first update of the run is 1).
	pub update: u64,
	/// The exact place and level.
	pub place: (f64, f64, i32),
	/// The look vector of the update (the body angle plus the twist, east and south).
	pub look: (f64, f64),
	/// The aim state of the character.
	pub aiming: bool,
	/// The flags of each square of the box, row by row.
	pub squares: Vec<SquareFlags>,
}
