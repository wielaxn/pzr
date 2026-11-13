//! The recipes a character knows, by name, in the order they were learned.

/// The known recipes of a character. A name may be there twice: the profession and a trait that grant the same recipe both add it (spec/sim/player-creation.md PS5).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KnownRecipes {
	names: Vec<String>,
}

impl KnownRecipes {
	/// A character that knows no recipe.
	pub fn new() -> Self {
		Self::default()
	}

	/// Whether the recipe is known.
	pub fn knows(
		&self,
		name: &str,
	) -> bool {
		self.names.iter().any(|known| known == name)
	}

	/// Adds the recipe, even when it is known already (a definition's grant is appended as written).
	pub fn append(
		&mut self,
		name: &str,
	) {
		self.names.push(name.to_owned());
	}

	/// Learns the recipe unless it is known already; true when it was new.
	pub fn learn(
		&mut self,
		name: &str,
	) -> bool {
		if self.knows(name) {
			return false;
		}
		self.append(name);
		true
	}

	/// The names in the order they were added.
	pub fn names(&self) -> &[String] {
		&self.names
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn learning_a_known_recipe_adds_nothing_and_appending_adds_a_second_copy() {
		let mut recipes = KnownRecipes::new();
		assert!(recipes.learn("Generator"));
		assert!(!recipes.learn("Generator"));
		recipes.append("Generator");
		assert_eq!(recipes.names(), ["Generator", "Generator"]);
	}
}
