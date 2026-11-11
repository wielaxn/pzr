//! The groups of body locations the game's Lua defines: `Human` for the worn clothes and the other groups a mod makes.
//! spec: render.models.assembly.001 MA3.

use super::locations::BodyLocations;

/// The group the worn clothes of a person belong to.
pub const HUMAN_GROUP: &str = "Human";

/// Every group by name, in the order the Lua asked for them.
#[derive(Debug, Clone, Default)]
pub struct LocationGroups {
	groups: Vec<(String, BodyLocations)>,
}

impl LocationGroups {
	/// The position of the group of that name; a group nobody asked for before is made empty.
	pub fn group_index(
		&mut self,
		name: &str,
	) -> usize {
		if let Some(at) = self.groups.iter().position(|(known, _)| known == name) {
			return at;
		}
		self.groups.push((name.to_owned(), BodyLocations::default()));
		self.groups.len() - 1
	}

	pub fn group(
		&self,
		name: &str,
	) -> Option<&BodyLocations> {
		self.groups.iter().find(|(known, _)| known == name).map(|(_, group)| group)
	}

	/// The group at a position from [`LocationGroups::group_index`].
	pub fn at(
		&self,
		index: usize,
	) -> Option<&BodyLocations> {
		self.groups.get(index).map(|(_, group)| group)
	}

	pub fn at_mut(
		&mut self,
		index: usize,
	) -> Option<&mut BodyLocations> {
		self.groups.get_mut(index).map(|(_, group)| group)
	}

	pub fn name_at(
		&self,
		index: usize,
	) -> Option<&str> {
		self.groups.get(index).map(|(name, _)| name.as_str())
	}

	/// The person's group, when the Lua defined it.
	pub fn human(&self) -> Option<&BodyLocations> {
		self.group(HUMAN_GROUP)
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn asking_for_a_group_twice_gives_one_group() {
		let mut groups = LocationGroups::default();
		let first = groups.group_index(HUMAN_GROUP);
		assert_eq!(groups.group_index(HUMAN_GROUP), first);
		assert!(groups.human().is_some_and(BodyLocations::is_empty));
	}
}
