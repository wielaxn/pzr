use pz_world::WalkFacts;

/// What all the objects on one square say together about walking onto it (spec `sim/object-collision.md`, OB1 and OB2). The facts of the
/// objects are joined first, so a bench and a fence piece on one square count as one square.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct JoinedWalkFacts {
	/// An object fills the square (`solid`).
	pub solid: bool,
	/// An object fills the square but can be seen over (`solidtrans`).
	pub solid_trans: bool,
	/// An object carries a low fence or wall piece on the north or the west edge (`HoppableN`, `HoppableW`).
	pub low_fence: bool,
	/// An object carries a window on the north edge.
	pub window_north: bool,
	/// An object carries a window on the west edge.
	pub window_west: bool,
}

impl JoinedWalkFacts {
	/// The facts of the objects of one square.
	pub fn of_objects(objects: impl IntoIterator<Item = WalkFacts>) -> JoinedWalkFacts {
		objects.into_iter().fold(JoinedWalkFacts::default(), JoinedWalkFacts::with_object)
	}

	fn with_object(
		self,
		object: WalkFacts,
	) -> JoinedWalkFacts {
		JoinedWalkFacts {
			solid: self.solid || object.solid,
			solid_trans: self.solid_trans || object.solid_trans,
			low_fence: self.low_fence || object.north.low_fence || object.west.low_fence,
			window_north: self.window_north || object.north.window,
			window_west: self.window_west || object.west.window,
		}
	}
}
