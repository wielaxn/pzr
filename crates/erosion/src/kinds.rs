//! The kinds of trees, bushes and plants (`spec/data/erosion-kinds.tsv`): names, picture sheets and flowering windows.

use crate::category::Category;
use crate::error::ErosionError;
use crate::tsv;

const TABLE: &str = "erosion-kinds.tsv";
const KINDS_TSV: &str = include_str!("../../../spec/data/erosion-kinds.tsv");

/// Size markers of the larger tree sheets: `e_dogwood_1` has the sheets `e_dogwoodJUMBO_1`, `e_dogwoodJUMBOXL_1` and
/// `e_dogwoodJUMBOXXL_1` (R33).
pub const SIZE_JUMBO: &str = "JUMBO";
pub const SIZE_EXTRA_LARGE: &str = "JUMBOXL";
pub const SIZE_EXTRA_EXTRA_LARGE: &str = "JUMBOXXL";
const SHEET_SUFFIX: &str = "_1";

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
mod tests;
