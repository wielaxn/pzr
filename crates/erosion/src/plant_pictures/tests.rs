use super::*;

fn placements(plants: &mut PlantPictures, kind: u8, list: PictureList, count: usize) -> Vec<u8> {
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
