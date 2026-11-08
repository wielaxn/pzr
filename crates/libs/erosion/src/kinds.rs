//! The kinds of trees, bushes and plants (`spec/data/erosion-kinds.tsv`): names, picture sheets and flowering windows.

use crate::category::Category;
use crate::error::ErosionError;
use crate::tsv;

const TABLE: &str = "erosion-kinds.tsv";
const KINDS_TSV: &str = include_str!("../../../../spec/data/erosion-kinds.tsv");

/// Size markers of the larger tree sheets: `e_dogwood_1` has the sheets `e_dogwoodJUMBO_1`, `e_dogwoodJUMBOXL_1` and
/// `e_dogwoodJUMBOXXL_1` (R33).
pub const SIZE_JUMBO: &str = "JUMBO";
pub const SIZE_EXTRA_LARGE: &str = "JUMBOXL";
pub const SIZE_EXTRA_EXTRA_LARGE: &str = "JUMBOXXL";
const SHEET_SUFFIX: &str = "_1";

/// R33: the growth steps and the sheet each uses: steps 0 to 3 the plain sheet, 4 and 5 the jumbo sheet, 6 the extra
/// large and 7 the extra extra large.
pub const LAST_PLAIN_STEP: u8 = 3;
pub const FIRST_JUMBO_STEP: u8 = 4;
pub const LAST_JUMBO_STEP: u8 = 5;
pub const EXTRA_LARGE_STEP: u8 = 6;
pub const EXTRA_EXTRA_LARGE_STEP: u8 = 7;

/// How many kinds of plant there are (R16, R38).
pub const PLANT_KINDS: usize = 24;

/// One kind of tree, bush or plant.
#[derive(Debug, Clone, PartialEq)]
pub struct Kind {
	/// What the object list shows after the `~` (R39).
	pub name: String,
	/// The picture sheet of a tree, for example `e_dogwood_1`; empty for bushes and plants.
	pub sheet: String,
	/// A tree that changes with the season (not an evergreen).
	pub seasonal: bool,
	/// A bush or plant that can flower.
	pub flowers: bool,
	/// The flowering window as fractions of the summer (R37).
	pub bloom_start: f32,
	pub bloom_end: f32,
}

impl Kind {
	/// The tree's sheet for a larger size: the sheet with its `_1` replaced by the size marker and `_1` (R33).
	/// `None` for a kind without a sheet.
	pub fn sheet_variant(&self, size: &str) -> Option<String> {
		let stem = self.sheet.strip_suffix(SHEET_SUFFIX)?;
		Some(format!("{stem}{size}{SHEET_SUFFIX}"))
	}
}

/// All kinds, by category and kind number (0-based).
#[derive(Debug, Clone, PartialEq)]
pub struct Kinds {
	trees: Vec<Kind>,
	bushes: Vec<Kind>,
	plants: Vec<Kind>,
}

impl Kinds {
	/// The built-in table, read from `spec/data/erosion-kinds.tsv`.
	pub fn built_in() -> Result<Kinds, ErosionError> {
		Kinds::parse(KINDS_TSV)
	}

	/// Reads the table text. The kind numbers of each category must run 0, 1, 2 ... in order.
	pub fn parse(text: &str) -> Result<Kinds, ErosionError> {
		let mut kinds = Kinds {
			trees: Vec::new(),
			bushes: Vec::new(),
			plants: Vec::new(),
		};
		for (line, row) in tsv::data_rows(text) {
			let category = tsv::field(TABLE, line, &row, 0)?;
			let category = Category::listed(category)
				.ok_or_else(|| tsv::bad(TABLE, line, format!("unknown category {category:?}")))?;
			let number = tsv::whole(TABLE, line, &row, 1)?;
			let kind = read_kind(line, &row)?;
			let list = kinds.list_mut(category);
			if number != list.len() as i64 {
				return Err(tsv::bad(TABLE, line, "kind numbers are not in order"));
			}
			list.push(kind);
		}
		Ok(kinds)
	}

	/// The kind with this number, if there is one.
	pub fn get(&self, category: Category, kind: usize) -> Option<&Kind> {
		self.list(category).get(kind)
	}

	/// How many kinds the category has.
	pub fn count(&self, category: Category) -> usize {
		self.list(category).len()
	}

	/// The tree kind whose picture sheet is `sheet`, and its number.
	pub fn tree_with_sheet(&self, sheet: &str) -> Option<usize> {
		self.trees.iter().position(|tree| tree.sheet == sheet)
	}

	/// Every tree kind with its number.
	pub fn trees(&self) -> impl Iterator<Item = (usize, &Kind)> {
		self.trees.iter().enumerate()
	}

	fn list(&self, category: Category) -> &[Kind] {
		match category {
			Category::Tree => &self.trees,
			Category::Bush => &self.bushes,
			Category::Plant => &self.plants,
			Category::Grass => &[],
		}
	}

	fn list_mut(&mut self, category: Category) -> &mut Vec<Kind> {
		match category {
			Category::Tree => &mut self.trees,
			Category::Bush => &mut self.bushes,
			// Grass has no kind rows; `parse` never asks for it (it is not a listed category).
			Category::Plant | Category::Grass => &mut self.plants,
		}
	}
}

fn read_kind(line: usize, row: &[&str]) -> Result<Kind, ErosionError> {
	Ok(Kind {
		name: tsv::field(TABLE, line, row, 2)?.to_owned(),
		sheet: tsv::field(TABLE, line, row, 3)?.to_owned(),
		seasonal: tsv::whole(TABLE, line, row, 4)? == 1,
		flowers: tsv::whole(TABLE, line, row, 5)? == 1,
		bloom_start: tsv::float(TABLE, line, row, 6)?,
		bloom_end: tsv::float(TABLE, line, row, 7)?,
	})
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_built_in_table_has_all_kinds() {
		let kinds = Kinds::built_in().expect("the spec table parses");
		assert_eq!(kinds.count(Category::Tree), 11);
		assert_eq!(kinds.count(Category::Bush), 16);
		assert_eq!(kinds.count(Category::Plant), 24);
		assert_eq!(kinds.count(Category::Grass), 0);
	}

	#[test]
	fn a_tree_kind_has_its_name_sheet_and_season_flag() {
		let kinds = Kinds::built_in().unwrap();
		let dogwood = kinds.get(Category::Tree, 5).unwrap();
		assert_eq!(dogwood.name, "Dogwood");
		assert_eq!(dogwood.sheet, "e_dogwood_1");
		assert!(dogwood.seasonal);
		let holly = kinds.get(Category::Tree, 0).unwrap();
		assert!(!holly.seasonal);
		assert_eq!(kinds.tree_with_sheet("e_dogwood_1"), Some(5));
		assert_eq!(kinds.tree_with_sheet("e_dogwood_2"), None);
	}

	#[test]
	fn a_flowering_bush_has_its_window() {
		let kinds = Kinds::built_in().unwrap();
		let ninebark = kinds.get(Category::Bush, 1).unwrap();
		assert!(ninebark.flowers);
		assert_eq!((ninebark.bloom_start, ninebark.bloom_end), (0.65, 0.75));
		assert_eq!(kinds.get(Category::Bush, 16), None);
	}

	#[test]
	fn larger_sheets_replace_the_trailing_one() {
		let kinds = Kinds::built_in().unwrap();
		let dogwood = kinds.get(Category::Tree, 5).unwrap();
		assert_eq!(
			dogwood.sheet_variant(SIZE_JUMBO).as_deref(),
			Some("e_dogwoodJUMBO_1")
		);
		assert_eq!(
			dogwood.sheet_variant(SIZE_EXTRA_LARGE).as_deref(),
			Some("e_dogwoodJUMBOXL_1")
		);
		assert_eq!(
			dogwood.sheet_variant(SIZE_EXTRA_EXTRA_LARGE).as_deref(),
			Some("e_dogwoodJUMBOXXL_1")
		);
		let bush = kinds.get(Category::Bush, 0).unwrap();
		assert_eq!(bush.sheet_variant(SIZE_JUMBO), None);
	}

	const HEADER: &str =
		"category\tkind\tname\tsheet\tseasonal\tflower\tbloom_start\tbloom_end\tcycle\n";

	#[test]
	fn malformed_tables_are_refused_without_a_panic() {
		let cases = [
			"tree\t0\tOak\te_oak_1\t1\t0\t0\n",         // a column is missing
			"shrub\t0\tOak\te_oak_1\t1\t0\t0\t0\t60\n", // unknown category
			"tree\t1\tOak\te_oak_1\t1\t0\t0\t0\t60\n",  // kinds not in order
			"tree\tzero\tOak\te_oak_1\t1\t0\t0\t0\t60\n", // kind is not a number
			"tree\t0\tOak\te_oak_1\t1\t0\tsoon\t0\t60\n", // window is not a number
			"grass\t0\tGrass\t\t0\t0\t0\t0\t60\n",      // grass has no kinds
		];
		for body in cases {
			let error = Kinds::parse(&format!("{HEADER}{body}")).unwrap_err();
			assert!(
				matches!(
					error,
					ErosionError::BadTable {
						table: "erosion-kinds.tsv",
						..
					}
				),
				"{body}"
			);
		}
	}

	#[test]
	fn comments_blank_lines_and_the_header_are_skipped() {
		let text = format!("# note\n\n{HEADER}# more\ntree\t0\tOak\te_oak_1\t1\t0\t0\t0\t60\n");
		let kinds = Kinds::parse(&text).unwrap();
		assert_eq!(kinds.count(Category::Tree), 1);
		assert_eq!(kinds.get(Category::Tree, 0).unwrap().name, "Oak");
	}
}
