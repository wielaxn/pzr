//! What the shipped Lua registers about the map while the world loads and the engine keeps for the rules that read it later (spec/sim/live-start.md
//! LS31): tile and container overlays, bent and broken fence tiles, the handlers that run for a sprite when a map object loads or is made, and the
//! basement definitions. Each registration keeps the Lua value it was given.

use pz_lua::Value;

/// What a registration is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegistrationKind {
	TileOverlays,
	ContainerOverlays,
	/// The fence tiles of one table version.
	BentFences,
	BrokenFenceTiles,
	DebrisTiles,
	/// A handler to run for a sprite when its map object is loaded from a save.
	SpriteLoadHandler,
	/// A handler to run for a sprite when its map object is made new.
	SpriteNewHandler,
	BasementAccess,
	BasementDefinitions,
	BasementSpawnLocations,
	BasementSpawnLocation,
	/// The replacement list of a key of the text templates.
	TemplateKey,
}

/// One registration: what it is, the name it is filed under (a version, a sprite, a basement file) and the value.
#[derive(Clone, Debug)]
pub struct Registration {
	pub kind: RegistrationKind,
	pub key: String,
	pub value: Value,
	/// The order a sprite handler runs in among the handlers of its sprite; zero for the other kinds.
	pub priority: i64,
}

/// Every registration so far, in the order made.
#[derive(Clone, Debug, Default)]
pub struct MapDataRegistry {
	entries: Vec<Registration>,
}

impl MapDataRegistry {
	pub fn add(
		&mut self,
		kind: RegistrationKind,
		key: &str,
		value: Value,
	) {
		self.add_with_priority(kind, key, value, 0);
	}

	pub fn add_with_priority(
		&mut self,
		kind: RegistrationKind,
		key: &str,
		value: Value,
		priority: i64,
	) {
		self.entries.push(Registration {
			kind,
			key: key.to_owned(),
			value,
			priority,
		});
	}

	/// The registrations of one kind, in the order made.
	pub fn of(
		&self,
		kind: RegistrationKind,
	) -> impl Iterator<Item = &Registration> {
		self.entries.iter().filter(move |entry| entry.kind == kind)
	}

	pub fn count(
		&self,
		kind: RegistrationKind,
	) -> usize {
		self.of(kind).count()
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn registrations_are_kept_by_kind_in_order() {
		let mut registry = MapDataRegistry::default();
		registry.add(RegistrationKind::TileOverlays, "", Value::Nil);
		registry.add_with_priority(
			RegistrationKind::SpriteLoadHandler,
			"camping_01_4",
			Value::Nil,
			5,
		);
		registry.add(RegistrationKind::TileOverlays, "second", Value::Nil);
		let keys: Vec<&str> =
			registry.of(RegistrationKind::TileOverlays).map(|e| e.key.as_str()).collect();
		assert_eq!(keys, ["", "second"]);
		assert_eq!(registry.count(RegistrationKind::SpriteLoadHandler), 1);
		assert_eq!(registry.of(RegistrationKind::SpriteLoadHandler).next().unwrap().priority, 5);
		assert_eq!(registry.count(RegistrationKind::BentFences), 0);
	}
}
