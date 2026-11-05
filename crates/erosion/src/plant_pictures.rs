//! The picture of a plant in spring or autumn (spec `spec/data/erosion.md`, R38; quirk Q065).
//!
//! The original shows plants in spring and autumn from a running cycle in placement order, not from the position:
//! every plant kind has, for each of the two lists of eight pictures, one position that moves on every request, a
//! placement asks twice and shows the second answer. This is the quirk `quirk-erosion-plant-picture-cycle` (registry
//! `docs/parity/fixes.md`, Q065): on in the faithful profile. With it off, the picture is chosen by the square's
//! position alone, so the same square shows the same picture in every run and load order.

/// Plant kinds (24) and the two lists of pictures (spring, autumn).
const PLANT_KINDS: usize = 24;
const PICTURES_PER_LIST: u8 = 8;
/// Multipliers that spread a square position over the pictures when the cycle is off (public spatial hashing
/// constants).
const X_MIX: u32 = 73_856_093;
const Y_MIX: u32 = 19_349_663;
const MIX_SHIFT: u32 = 16;

/// The run-time switches of erosion (registry `docs/parity/fixes.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ErosionSwitches {
	/// `quirk-erosion-plant-picture-cycle` (Q065): spring and autumn plant pictures follow the placement cycle.
	pub plant_picture_cycle: bool,
}

impl ErosionSwitches {
	/// The faithful profile: every quirk on.
	pub const FAITHFUL: ErosionSwitches = ErosionSwitches {
		plant_picture_cycle: true,
	};
	/// The clean profile: every quirk off.
	pub const CLEAN: ErosionSwitches = ErosionSwitches {
		plant_picture_cycle: false,
	};
}

/// Which list of eight plant pictures a season uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PictureList {
	/// Pictures 0 to 7.
	Spring,
	/// Pictures 8 to 15.
	Autumn,
}

impl PictureList {
	fn index(self) -> usize {
		match self {
			PictureList::Spring => 0,
			PictureList::Autumn => 1,
		}
	}

	/// The number of the list's first picture.
	pub fn first_picture(self) -> u8 {
		match self {
			PictureList::Spring => 0,
			PictureList::Autumn => PICTURES_PER_LIST,
		}
	}
}

/// The state of one run's plant pictures: a cycle position for each plant kind and list.
#[derive(Debug, Clone)]
pub struct PlantPictures {
	switches: ErosionSwitches,
	positions: [[u8; 2]; PLANT_KINDS],
}

impl PlantPictures {
	/// A fresh run: every position at the start of its list.
	pub fn new(switches: ErosionSwitches) -> PlantPictures {
		PlantPictures {
			switches,
			positions: [[0; 2]; PLANT_KINDS],
		}
	}

	/// The picture (0 to 7, within the list) a newly placed plant shows: the second of two requests (R38).
	pub fn for_placement(&mut self, kind: u8, list: PictureList, x: i32, y: i32) -> u8 {
		if !self.switches.plant_picture_cycle {
			return picture_by_position(x, y);
		}
		self.request(kind, list);
		self.request(kind, list)
	}

	/// The picture an existing plant shows after its display season changed: one request (R38).
	pub fn for_change(&mut self, kind: u8, list: PictureList, x: i32, y: i32) -> u8 {
		if !self.switches.plant_picture_cycle {
			return picture_by_position(x, y);
		}
		self.request(kind, list)
	}

	/// The answer at the kind's position, which then moves on by one.
	fn request(&mut self, kind: u8, list: PictureList) -> u8 {
		let Some(position) = self
			.positions
			.get_mut(usize::from(kind))
			.map(|lists| &mut lists[list.index()])
		else {
			return 0;
		};
		let answer = *position;
		*position = (answer + 1) % PICTURES_PER_LIST;
		answer
	}
}

/// The picture of a square when the cycle is off: a mix of its position, 0 to 7.
fn picture_by_position(x: i32, y: i32) -> u8 {
	let mixed = (x as u32).wrapping_mul(X_MIX) ^ (y as u32).wrapping_mul(Y_MIX);
	((mixed >> MIX_SHIFT) % u32::from(PICTURES_PER_LIST)) as u8
}

#[cfg(test)]
mod tests;
