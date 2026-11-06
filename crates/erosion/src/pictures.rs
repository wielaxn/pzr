//! The picture names of an erosion object (spec `spec/data/erosion.md`, R32 to R36, R39): the base picture and the
//! attached pictures of grass, trees, bushes and plants, from the step, the display season and the bloom.

use crate::display_season::{AUTUMN_DISPLAY, EARLY_SUMMER_DISPLAY, SPRING_DISPLAY};
use crate::kinds::{
	EXTRA_LARGE_STEP, FIRST_JUMBO_STEP, Kind, LAST_JUMBO_STEP, LAST_PLAIN_STEP,
	SIZE_EXTRA_EXTRA_LARGE, SIZE_EXTRA_LARGE, SIZE_JUMBO,
};
use crate::record::GRASS_LAST_STEP;

/// The name every grass object carries (R39).
pub const GRASS_NAME: &str = "Grass";

/// The pictures of one erosion object: the picture it is drawn with and the pictures attached to it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Look {
	/// The picture name; empty for a plant in winter, which draws nothing (R36).
	pub picture: String,
	pub attached: Vec<String>,
}

/// R32: grass pictures come in blocks of 24 by display season, rows of 8 by step (row 0 is fully grown).
const GRASS_BLOCK: u32 = 24;
const GRASS_ROW: u32 = 8;

/// R32: `e_newgrass_1_Q`.
pub fn grass_look(column: u8, step: u8, display_season: u8) -> Look {
	let block = u32::from(display_season.saturating_sub(1));
	let row = u32::from(GRASS_LAST_STEP).saturating_sub(u32::from(step));
	let number = GRASS_BLOCK * block + GRASS_ROW * row + u32::from(column);
	Look {
		picture: format!("e_newgrass_1_{number}"),
		attached: Vec::new(),
	}
}

/// R33: a seasonal tree's attached picture index is the display season plus one (spring 2, summer 3, 4, autumn 5).
const SEASON_PICTURE_OFFSET: u8 = 1;
const PLAIN_PICTURES_PER_SEASON: u32 = 4;
const JUMBO_PICTURES_PER_SEASON: u32 = 2;

/// R33: the base picture and, for a seasonal tree in a leaf season, the attached seasonal picture.
pub fn tree_look(kind: &Kind, step: u8, display_season: u8) -> Look {
	let sheet = |size| sized_sheet(kind, size);
	let base = match step {
		0..=LAST_PLAIN_STEP => format!("{}_{step}", kind.sheet),
		FIRST_JUMBO_STEP..=LAST_JUMBO_STEP => {
			format!("{}_{}", sheet(SIZE_JUMBO), step - FIRST_JUMBO_STEP)
		}
		EXTRA_LARGE_STEP => format!("{}_0", sheet(SIZE_EXTRA_LARGE)),
		_ => format!("{}_0", sheet(SIZE_EXTRA_EXTRA_LARGE)),
	};
	let mut look = Look {
		picture: base,
		attached: Vec::new(),
	};
	if kind.seasonal && (SPRING_DISPLAY..=AUTUMN_DISPLAY).contains(&display_season) {
		let index = u32::from(display_season + SEASON_PICTURE_OFFSET);
		let step_number = u32::from(step);
		look.attached.push(match step {
			0..=LAST_PLAIN_STEP => format!(
				"{}_{}",
				kind.sheet,
				index * PLAIN_PICTURES_PER_SEASON + step_number
			),
			FIRST_JUMBO_STEP..=LAST_JUMBO_STEP => format!(
				"{}_{}",
				sheet(SIZE_JUMBO),
				index * JUMBO_PICTURES_PER_SEASON + step_number - u32::from(FIRST_JUMBO_STEP)
			),
			EXTRA_LARGE_STEP => format!("{}_{index}", sheet(SIZE_EXTRA_LARGE)),
			_ => format!("{}_{index}", sheet(SIZE_EXTRA_EXTRA_LARGE)),
		});
	}
	look
}

fn sized_sheet(kind: &Kind, size: &str) -> String {
	kind.sheet_variant(size)
		.unwrap_or_else(|| kind.sheet.clone())
}

/// R34: bush pictures are `f_bushes_1_N`; the base picture and the attached ones are 8 apart per step.
const BUSH_KINDS_PER_ROW: u32 = 8;
const BUSH_STEP_ROW: u32 = 8;
const BUSH_SPRING_BASE: u32 = 32;
const BUSH_AUTUMN_BASE: u32 = 48;
const BUSH_SUMMER_BASE: u32 = 64;
const BUSH_BLOOM_BASE: u32 = 80;
const BUSH_SUMMER_STEP_ROW: u32 = 32;

/// R34: the bush's base picture, its seasonal attached picture and, in bloom, the flower picture.
pub fn bush_look(kind: u8, step: u8, display_season: u8, in_bloom: bool) -> Look {
	let (kind, step) = (u32::from(kind), u32::from(step));
	let in_row = kind % BUSH_KINDS_PER_ROW + BUSH_STEP_ROW * step;
	let summer_row = kind + BUSH_SUMMER_STEP_ROW * step;
	let mut attached = Vec::new();
	match display_season {
		SPRING_DISPLAY => attached.push(bush_picture(BUSH_SPRING_BASE + in_row)),
		AUTUMN_DISPLAY => attached.push(bush_picture(BUSH_AUTUMN_BASE + in_row)),
		EARLY_SUMMER_DISPLAY => attached.push(bush_picture(BUSH_SUMMER_BASE + summer_row)),
		_ => {}
	}
	if in_bloom {
		attached.push(bush_picture(BUSH_BLOOM_BASE + summer_row));
	}
	Look {
		picture: bush_picture(in_row),
		attached,
	}
}

fn bush_picture(number: u32) -> String {
	format!("f_bushes_1_{number}")
}

/// R36: plant pictures are `d_plants_1_N`: spring 0 to 7, autumn 8 to 15, summer from 16 by kind, flowers 8 later.
const PLANT_SUMMER_FIRST: u32 = 16;
const PLANT_KINDS_PER_BLOCK: u32 = 8;
const PLANT_FLOWER_OFFSET: u32 = 8;

/// R36: the plant's picture. `list_picture` is the picture from the picture cycle (R38), already shifted to the
/// season's list (0 to 15); it is used for display seasons 1 and 4 only.
pub fn plant_look(kind: u8, display_season: u8, list_picture: u8, in_bloom: bool) -> Look {
	let summer_picture = summer_plant_picture(kind);
	let picture = match display_season {
		SPRING_DISPLAY | AUTUMN_DISPLAY => plant_picture(u32::from(list_picture)),
		EARLY_SUMMER_DISPLAY => plant_picture(summer_picture),
		_ => String::new(),
	};
	let mut attached = Vec::new();
	if in_bloom {
		attached.push(plant_picture(summer_picture + PLANT_FLOWER_OFFSET));
	}
	Look { picture, attached }
}

/// The summer picture of a plant kind: the block's first picture (16 for kinds 0 to 7, 24 for 8 to 15, 32 for 16 to
/// 23) plus the kind number.
fn summer_plant_picture(kind: u8) -> u32 {
	let kind = u32::from(kind);
	PLANT_SUMMER_FIRST + PLANT_KINDS_PER_BLOCK * (kind / PLANT_KINDS_PER_BLOCK) + kind
}

fn plant_picture(number: u32) -> String {
	format!("d_plants_1_{number}")
}

#[cfg(test)]
mod tests {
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
}
