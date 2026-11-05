use super::*;
use crate::kinds::Kinds;

fn tree(number: usize) -> Kind {
	Kinds::built_in()
		.unwrap()
		.get(crate::Category::Tree, number)
		.unwrap()
		.clone()
}

fn attached(look: &Look) -> Vec<&str> {
	look.attached.iter().map(String::as_str).collect()
}

#[test]
fn grass_picks_its_block_row_and_column() {
	// Column 4, fully grown (step 2), late summer (display season 3): block 2, row 0.
	assert_eq!(grass_look(4, 2, 3).picture, "e_newgrass_1_52");
	// Young (step 0) is row 2 of the block; spring is block 0.
	assert_eq!(grass_look(1, 0, 1).picture, "e_newgrass_1_17");
	assert_eq!(grass_look(0, 1, 5).picture, "e_newgrass_1_104");
	assert!(grass_look(4, 2, 3).attached.is_empty());
}

#[test]
fn a_tree_in_winter_or_an_evergreen_has_only_its_base_picture() {
	let dogwood = tree(5);
	let winter = tree_look(&dogwood, 1, 0);
	assert_eq!(winter.picture, "e_dogwood_1_1");
	assert!(winter.attached.is_empty());
	let holly = tree(0);
	let summer = tree_look(&holly, 2, 2);
	assert_eq!(summer.picture, "e_americanholly_1_2");
	assert!(summer.attached.is_empty());
}

#[test]
fn a_seasonal_tree_has_one_attached_picture_for_its_leaves() {
	let dogwood = tree(5);
	// Arguments: step, display season. Index 2, 3, 4, 5 for display seasons 1 to 4, four pictures per index.
	assert_eq!(attached(&tree_look(&dogwood, 1, 1)), ["e_dogwood_1_9"]);
	assert_eq!(attached(&tree_look(&dogwood, 2, 2)), ["e_dogwood_1_14"]);
	assert_eq!(attached(&tree_look(&dogwood, 0, 3)), ["e_dogwood_1_16"]);
	assert_eq!(attached(&tree_look(&dogwood, 3, 4)), ["e_dogwood_1_23"]);
}

#[test]
fn the_larger_trees_use_the_larger_sheets() {
	let dogwood = tree(5);
	let jumbo = tree_look(&dogwood, 4, 1);
	assert_eq!(jumbo.picture, "e_dogwoodJUMBO_1_0");
	assert_eq!(attached(&jumbo), ["e_dogwoodJUMBO_1_4"]);
	let jumbo_autumn = tree_look(&dogwood, 5, 4);
	assert_eq!(jumbo_autumn.picture, "e_dogwoodJUMBO_1_1");
	assert_eq!(attached(&jumbo_autumn), ["e_dogwoodJUMBO_1_11"]);
	let extra_large = tree_look(&dogwood, 6, 3);
	assert_eq!(extra_large.picture, "e_dogwoodJUMBOXL_1_0");
	assert_eq!(attached(&extra_large), ["e_dogwoodJUMBOXL_1_4"]);
	let extra_extra_large = tree_look(&dogwood, 7, 2);
	assert_eq!(extra_extra_large.picture, "e_dogwoodJUMBOXXL_1_0");
	assert_eq!(attached(&extra_extra_large), ["e_dogwoodJUMBOXXL_1_3"]);
}

#[test]
fn a_bush_has_a_base_picture_and_an_attached_one_for_the_season() {
	assert_eq!(
		bush_look(3, 1, 2, false),
		Look {
			picture: "f_bushes_1_11".to_owned(),
			attached: vec!["f_bushes_1_99".to_owned()],
		}
	);
	assert_eq!(attached(&bush_look(3, 1, 1, false)), ["f_bushes_1_43"]);
	assert_eq!(attached(&bush_look(3, 1, 4, false)), ["f_bushes_1_59"]);
	assert!(bush_look(3, 1, 0, false).attached.is_empty());
	assert_eq!(bush_look(11, 0, 0, false).picture, "f_bushes_1_3");
}

#[test]
fn a_bush_in_bloom_has_one_more_attached_picture_after_the_season() {
	assert_eq!(
		attached(&bush_look(3, 1, 2, true)),
		["f_bushes_1_99", "f_bushes_1_115"]
	);
	assert_eq!(attached(&bush_look(3, 0, 0, true)), ["f_bushes_1_83"]);
}

#[test]
fn a_plant_picture_follows_the_display_season() {
	assert_eq!(plant_look(9, 1, 3, false).picture, "d_plants_1_3");
	assert_eq!(plant_look(9, 4, 11, false).picture, "d_plants_1_11");
	assert_eq!(plant_look(0, 2, 0, false).picture, "d_plants_1_16");
	assert_eq!(plant_look(9, 2, 0, false).picture, "d_plants_1_33");
	assert_eq!(plant_look(17, 2, 0, false).picture, "d_plants_1_49");
}

#[test]
fn a_plant_in_winter_draws_nothing() {
	let look = plant_look(9, 0, 0, false);
	assert_eq!(look.picture, "");
	assert!(look.attached.is_empty());
}

#[test]
fn a_plant_in_bloom_has_its_flower_attached() {
	assert_eq!(attached(&plant_look(9, 2, 0, true)), ["d_plants_1_41"]);
	assert_eq!(attached(&plant_look(2, 2, 0, true)), ["d_plants_1_26"]);
}
