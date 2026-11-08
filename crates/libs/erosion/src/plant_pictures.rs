//! The picture of a plant in spring or autumn (spec `spec/data/erosion.md`, R38; quirk Q065).
//!
//! The original shows plants in spring and autumn from a running cycle in placement order, not from the position:
//! every plant kind has, for each of the two lists of eight pictures, one position that moves on every request, a
//! placement asks twice and shows the second answer. This is the quirk `quirk-erosion-plant-picture-cycle` (registry
//! `docs/parity/fixes.md`, Q065): on in the faithful profile. With it off, the picture is chosen by the square's
//! position alone, so the same square shows the same picture in every run and load order.

use crate::kinds::PLANT_KINDS;

/// Pictures in each of the two lists (spring, autumn) a plant kind has.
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

	// pzr:quirk Q065 faithful.render.erosion a placed plant shows the second answer of a running picture cycle, not a function of position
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
mod tests {
	use super::*;

	fn placements(
		plants: &mut PlantPictures,
		kind: u8,
		list: PictureList,
		count: usize,
	) -> Vec<u8> {
		(0..count)
			.map(|_| plants.for_placement(kind, list, 0, 0))
			.collect()
	}

	#[test]
	fn successive_placements_of_a_kind_show_every_second_picture() {
		let mut plants = PlantPictures::new(ErosionSwitches::FAITHFUL);
		assert_eq!(
			placements(&mut plants, 3, PictureList::Spring, 6),
			[1, 3, 5, 7, 1, 3]
		);
		assert_eq!(
			placements(&mut plants, 3, PictureList::Autumn, 5),
			[1, 3, 5, 7, 1]
		);
	}

	#[test]
	fn every_kind_and_list_has_its_own_position() {
		let mut plants = PlantPictures::new(ErosionSwitches::FAITHFUL);
		assert_eq!(placements(&mut plants, 0, PictureList::Spring, 2), [1, 3]);
		assert_eq!(placements(&mut plants, 1, PictureList::Spring, 2), [1, 3]);
		assert_eq!(placements(&mut plants, 0, PictureList::Autumn, 1), [1]);
		assert_eq!(placements(&mut plants, 0, PictureList::Spring, 1), [5]);
	}

	#[test]
	fn a_change_asks_once_and_moves_the_position_by_one() {
		let mut plants = PlantPictures::new(ErosionSwitches::FAITHFUL);
		assert_eq!(plants.for_placement(2, PictureList::Spring, 0, 0), 1);
		assert_eq!(plants.for_change(2, PictureList::Spring, 0, 0), 2);
		assert_eq!(plants.for_change(2, PictureList::Spring, 0, 0), 3);
		// The position is now 4: the next placement asks 4 then 5.
		assert_eq!(plants.for_placement(2, PictureList::Spring, 0, 0), 5);
	}

	#[test]
	fn a_new_run_starts_the_cycle_again() {
		let mut first = PlantPictures::new(ErosionSwitches::FAITHFUL);
		let mut second = PlantPictures::new(ErosionSwitches::FAITHFUL);
		placements(&mut first, 5, PictureList::Spring, 3);
		assert_eq!(placements(&mut second, 5, PictureList::Spring, 1), [1]);
	}

	#[test]
	fn without_the_quirk_the_picture_depends_on_the_position_only() {
		let mut plants = PlantPictures::new(ErosionSwitches::CLEAN);
		let first = plants.for_placement(4, PictureList::Spring, 10657, 9344);
		for _ in 0..10 {
			assert_eq!(
				plants.for_placement(4, PictureList::Spring, 10657, 9344),
				first
			);
			assert_eq!(
				plants.for_change(9, PictureList::Autumn, 10657, 9344),
				first
			);
		}
	}

	#[test]
	fn without_the_quirk_positions_use_all_eight_pictures() {
		let mut plants = PlantPictures::new(ErosionSwitches::CLEAN);
		let mut seen = [false; 8];
		for x in 0..40 {
			for y in 0..40 {
				let picture = plants.for_placement(0, PictureList::Spring, 10_000 + x, 9_000 + y);
				assert!(picture < 8);
				seen[usize::from(picture)] = true;
			}
		}
		assert!(seen.iter().all(|&shown| shown), "{seen:?}");
	}

	#[test]
	fn a_kind_that_does_not_exist_does_not_break_the_cycle() {
		let mut plants = PlantPictures::new(ErosionSwitches::FAITHFUL);
		assert_eq!(plants.for_placement(200, PictureList::Spring, 0, 0), 0);
		assert_eq!(plants.for_change(24, PictureList::Autumn, 0, 0), 0);
		assert_eq!(PictureList::Autumn.first_picture(), 8);
	}
}
