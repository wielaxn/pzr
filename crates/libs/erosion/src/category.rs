//! The four kinds of natural dressing a square can get.

/// What a record is: a tree, a bush, a plant or grass (spec `spec/data/erosion.md`, Outputs).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Category {
	Tree,
	Bush,
	Plant,
	Grass,
}

impl Category {
	/// The name the harness output uses.
	pub fn name(self) -> &'static str {
		match self {
			Category::Tree => "tree",
			Category::Bush => "bush",
			Category::Plant => "plant",
			Category::Grass => "grass",
		}
	}

	/// The category of a name in the tables, if it is one of the three that have kinds and lists.
	pub fn listed(name: &str) -> Option<Category> {
		match name {
			"tree" => Some(Category::Tree),
			"bush" => Some(Category::Bush),
			"plant" => Some(Category::Plant),
			_ => None,
		}
	}
}
