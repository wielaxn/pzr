//! The small spec tables the rules read: the permutation, the noise layers, the soil table, the growth chances and
//! the choice lists. They are compiled in from `spec/data/erosion-*.tsv`, so the spec files are the only copy.

use crate::category::Category;
use crate::error::ErosionError;
use crate::kinds::Kinds;
use crate::noise::{LayeredNoise, NoiseLayer, PERMUTATION_LENGTH};
use crate::tsv;

const PERMUTATION_TSV: &str = include_str!("../../../spec/data/erosion-permutation.tsv");
const NOISE_TSV: &str = include_str!("../../../spec/data/erosion-noise.tsv");
const SOIL_TSV: &str = include_str!("../../../spec/data/erosion-soil.tsv");
const CHANCES_TSV: &str = include_str!("../../../spec/data/erosion-chances.tsv");
const LISTS_TSV: &str = include_str!("../../../spec/data/erosion-lists.tsv");

/// Soil classes 0 to 11 (R7).
pub const SOIL_CLASSES: usize = 12;
/// Rows and columns of the soil table: tenths of moisture and of minerals.
const SOIL_TENTHS: usize = 10;
/// Noise values 0 to 99 have a row in the chance table (R21).
pub const NOISE_VALUES: usize = 100;

/// The chance in percent that a plain natural square starts each kind of growth (R21).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GrowthChances {
	pub tree: u8,
	pub bush: u8,
	pub plant: u8,
}

/// The choice lists of one category: for each soil class the kind numbers (0-based) a draw picks from (R23).
type KindLists = Vec<Vec<u8>>;

/// All the small tables of the erosion rules.
#[derive(Debug, Clone, PartialEq)]
pub struct SpecTables {
	pub square_noise: LayeredNoise,
	pub moisture_noise: LayeredNoise,
	pub minerals_noise: LayeredNoise,
	pub season_noise: LayeredNoise,
	soil: [[u8; SOIL_TENTHS]; SOIL_TENTHS],
	chances: Vec<GrowthChances>,
	tree_lists: KindLists,
	bush_lists: KindLists,
	plant_lists: KindLists,
	pub kinds: Kinds,
}

impl SpecTables {
	/// The built-in tables, parsed from the spec files compiled into the crate.
	pub fn built_in() -> Result<SpecTables, ErosionError> {
		let permutation = read_permutation(PERMUTATION_TSV)?;
		let noises = read_noise_layers(NOISE_TSV)?;
		let noise = |name: &str| LayeredNoise::new(&permutation, noises.get(name));
		Ok(SpecTables {
			square_noise: noise("square"),
			moisture_noise: noise("moisture"),
			minerals_noise: noise("minerals"),
			season_noise: noise("season"),
			soil: read_soil(SOIL_TSV)?,
			chances: read_chances(CHANCES_TSV)?,
			tree_lists: read_lists(LISTS_TSV, Category::Tree)?,
			bush_lists: read_lists(LISTS_TSV, Category::Bush)?,
			plant_lists: read_lists(LISTS_TSV, Category::Plant)?,
			kinds: Kinds::built_in()?,
		})
	}

	/// The soil class of a chunk with this moisture and these minerals, both from 0 to 1 (R7).
	pub fn soil_class(&self, moisture: f32, minerals: f32) -> u8 {
		self.soil[tenth(moisture)][tenth(minerals)]
	}

	/// The growth chances at a noise value; none for a value outside 0 to 99 (never seen).
	pub fn chances_at(&self, noise_value: i32) -> GrowthChances {
		usize::try_from(noise_value)
			.ok()
			.and_then(|index| self.chances.get(index))
			.copied()
			.unwrap_or_default()
	}

	/// The kinds a draw picks from for this category and soil class (R23); empty for grass and for a class that does
	/// not exist.
	pub fn choice_list(&self, category: Category, soil: u8) -> &[u8] {
		let lists = match category {
			Category::Tree => &self.tree_lists,
			Category::Bush => &self.bush_lists,
			Category::Plant => &self.plant_lists,
			Category::Grass => return &[],
		};
		lists.get(usize::from(soil)).map_or(&[], Vec::as_slice)
	}
}

/// The row or column of the soil table: the whole part of ten times the value, at most 9 (R7).
fn tenth(value: f32) -> usize {
	((value * 10.0) as usize).min(SOIL_TENTHS - 1)
}

fn read_permutation(text: &str) -> Result<[u8; PERMUTATION_LENGTH], ErosionError> {
	const TABLE: &str = "erosion-permutation.tsv";
	let mut permutation = [0u8; PERMUTATION_LENGTH];
	let mut seen = 0;
	for (line, row) in tsv::data_rows(text) {
		let index = tsv::whole(TABLE, line, &row, 0)?;
		let value = tsv::whole(TABLE, line, &row, 1)?;
		let slot = usize::try_from(index)
			.ok()
			.filter(|&slot| slot == seen && slot < PERMUTATION_LENGTH)
			.ok_or_else(|| tsv::bad(TABLE, line, "indexes are not 0, 1, 2 ... in order"))?;
		permutation[slot] =
			u8::try_from(value).map_err(|_| tsv::bad(TABLE, line, "value is not in 0 to 255"))?;
		seen += 1;
	}
	if seen != PERMUTATION_LENGTH {
		return Err(tsv::bad(
			TABLE,
			seen,
			"the permutation does not have 256 entries",
		));
	}
	Ok(permutation)
}

/// The layers of each noise, by noise name, in layer order.
struct NoiseLayers(Vec<(String, Vec<NoiseLayer>)>);

impl NoiseLayers {
	fn get(&self, name: &str) -> &[NoiseLayer] {
		self.0
			.iter()
			.find(|(noise, _)| noise == name)
			.map_or(&[], |(_, layers)| layers.as_slice())
	}
}

fn read_noise_layers(text: &str) -> Result<NoiseLayers, ErosionError> {
	const TABLE: &str = "erosion-noise.tsv";
	let mut noises: Vec<(String, Vec<NoiseLayer>)> = Vec::new();
	for (line, row) in tsv::data_rows(text) {
		let name = tsv::field(TABLE, line, &row, 0)?.to_owned();
		let seed = u8::try_from(tsv::whole(TABLE, line, &row, 2)?)
			.map_err(|_| tsv::bad(TABLE, line, "seed is not in 0 to 255"))?;
		let layer = NoiseLayer {
			seed,
			frequency: tsv::float(TABLE, line, &row, 3)?,
			weight: tsv::float(TABLE, line, &row, 4)?,
		};
		match noises.iter_mut().find(|(noise, _)| *noise == name) {
			Some((_, layers)) => layers.push(layer),
			None => noises.push((name, vec![layer])),
		}
	}
	Ok(NoiseLayers(noises))
}

fn read_soil(text: &str) -> Result<[[u8; SOIL_TENTHS]; SOIL_TENTHS], ErosionError> {
	const TABLE: &str = "erosion-soil.tsv";
	let mut soil = [[0u8; SOIL_TENTHS]; SOIL_TENTHS];
	let mut rows = 0;
	for (line, row) in tsv::data_rows(text) {
		let moisture = usize::try_from(tsv::whole(TABLE, line, &row, 0)?)
			.ok()
			.filter(|&moisture| moisture < SOIL_TENTHS)
			.ok_or_else(|| tsv::bad(TABLE, line, "moisture tenth is not in 0 to 9"))?;
		for (minerals, cell) in soil[moisture].iter_mut().enumerate() {
			let class = tsv::whole(TABLE, line, &row, minerals + 1)?;
			*cell = u8::try_from(class)
				.ok()
				.filter(|&class| usize::from(class) < SOIL_CLASSES)
				.ok_or_else(|| tsv::bad(TABLE, line, "soil class is not in 0 to 11"))?;
		}
		rows += 1;
	}
	if rows != SOIL_TENTHS {
		return Err(tsv::bad(
			TABLE,
			rows,
			"the soil table does not have 10 rows",
		));
	}
	Ok(soil)
}

fn read_chances(text: &str) -> Result<Vec<GrowthChances>, ErosionError> {
	const TABLE: &str = "erosion-chances.tsv";
	let mut chances = Vec::with_capacity(NOISE_VALUES);
	for (line, row) in tsv::data_rows(text) {
		if tsv::whole(TABLE, line, &row, 0)? != chances.len() as i64 {
			return Err(tsv::bad(
				TABLE,
				line,
				"noise values are not 0, 1, 2 ... in order",
			));
		}
		let percent = |column| {
			u8::try_from(tsv::whole(TABLE, line, &row, column)?)
				.map_err(|_| tsv::bad(TABLE, line, "chance is not in 0 to 255"))
		};
		chances.push(GrowthChances {
			tree: percent(1)?,
			bush: percent(2)?,
			plant: percent(3)?,
		});
	}
	if chances.len() != NOISE_VALUES {
		return Err(tsv::bad(
			TABLE,
			chances.len(),
			"the table does not have 100 rows",
		));
	}
	Ok(chances)
}

/// The lists of one category: rows `category, soil, slot, kind` with the kind written as the game lists it, one more
/// than the kind number.
fn read_lists(text: &str, wanted: Category) -> Result<KindLists, ErosionError> {
	const TABLE: &str = "erosion-lists.tsv";
	let mut lists: KindLists = vec![Vec::new(); SOIL_CLASSES];
	for (line, row) in tsv::data_rows(text) {
		if Category::listed(tsv::field(TABLE, line, &row, 0)?) != Some(wanted) {
			continue;
		}
		let soil = usize::try_from(tsv::whole(TABLE, line, &row, 1)?)
			.ok()
			.filter(|&soil| soil < SOIL_CLASSES)
			.ok_or_else(|| tsv::bad(TABLE, line, "soil class is not in 0 to 11"))?;
		if tsv::whole(TABLE, line, &row, 2)? != lists[soil].len() as i64 {
			return Err(tsv::bad(TABLE, line, "slots are not 0, 1, 2 ... in order"));
		}
		let listed = tsv::whole(TABLE, line, &row, 3)?;
		let kind = u8::try_from(listed - 1)
			.map_err(|_| tsv::bad(TABLE, line, "kind is not a positive number"))?;
		lists[soil].push(kind);
	}
	match lists.iter().position(Vec::is_empty) {
		Some(soil) => Err(tsv::bad(TABLE, soil, "a soil class has no list")),
		None => Ok(lists),
	}
}

#[cfg(test)]
mod tests;
