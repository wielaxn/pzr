//! The picture names of an erosion object (spec `spec/data/erosion.md`, R32 to R36, R39): the base picture and the
//! attached pictures of grass, trees, bushes and plants, from the step, the display season and the bloom.

use crate::kinds::{Kind, SIZE_EXTRA_EXTRA_LARGE, SIZE_EXTRA_LARGE, SIZE_JUMBO};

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
const GRASS_LAST_STEP: u32 = 2;

/// R32: `e_newgrass_1_Q`.
pub fn grass_look(column: u8, step: u8, display_season: u8) -> Look {
	let block = u32::from(display_season.saturating_sub(1));
	let row = GRASS_LAST_STEP.saturating_sub(u32::from(step));
	let number = GRASS_BLOCK * block + GRASS_ROW * row + u32::from(column);
	Look {
		picture: format!("e_newgrass_1_{number}"),
		attached: Vec::new(),
	}
}

/// R33: steps 0 to 3 use the plain sheet, 4 and 5 the jumbo sheet, 6 the extra large and 7 the extra extra large.
const LAST_PLAIN_STEP: u8 = 3;
const FIRST_JUMBO_STEP: u8 = 4;
const LAST_JUMBO_STEP: u8 = 5;
const EXTRA_LARGE_STEP: u8 = 6;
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
	if kind.seasonal && (1..=4).contains(&display_season) {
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
		1 => attached.push(bush_picture(BUSH_SPRING_BASE + in_row)),
		4 => attached.push(bush_picture(BUSH_AUTUMN_BASE + in_row)),
		2 => attached.push(bush_picture(BUSH_SUMMER_BASE + summer_row)),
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
		1 | 4 => plant_picture(u32::from(list_picture)),
		2 => plant_picture(summer_picture),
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
mod tests;
