use pz_world::{EdgeWalk, WalkFacts};

/// What all the objects on one square say together about walking onto it (spec `sim/object-collision.md`, OB1 and OB2). The facts of the
/// objects are joined first, so a bench and a fence piece on one square count as one square.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct JoinedWalkFacts {
	/// An object fills the square (`solid`).
	pub solid: bool,
	/// An object fills the square but can be seen over (`solidtrans`).
	pub solid_trans: bool,
	/// A low fence or wall piece the square holds counts on the north or the west edge (`HoppableN`, `HoppableW`): the flag of the joined square is kept only
	/// where no other object collides on the same edge without being hoppable (a wall behind a railing, a wall beside a hoppable chair), `EdgeAccount`.
	pub low_fence: bool,
	/// An object carries a window on the north edge.
	pub window_north: bool,
	/// An object carries a window on the west edge.
	pub window_west: bool,
}

/// What the objects of a square put on one edge: whether one is hoppable and whether one collides without being hoppable.
#[derive(Clone, Copy, Default)]
struct EdgeAccount {
	hoppable: bool,
	blocked_for_good: bool,
}

impl EdgeAccount {
	fn with_edge(
		self,
		edge: EdgeWalk,
	) -> EdgeAccount {
		EdgeAccount {
			hoppable: self.hoppable || edge.low_fence,
			blocked_for_good: self.blocked_for_good || (edge.collides && !edge.low_fence),
		}
	}

	/// The edge counts as hoppable when an object says so and no other object on the edge collides without it.
	fn counts_as_hoppable(self) -> bool {
		self.hoppable && !self.blocked_for_good
	}
}

impl JoinedWalkFacts {
	/// The facts of the objects of one square.
	pub fn of_objects(objects: impl IntoIterator<Item = WalkFacts>) -> JoinedWalkFacts {
		let (mut north, mut west) = (EdgeAccount::default(), EdgeAccount::default());
		let mut joined = JoinedWalkFacts::default();
		for object in objects {
			north = north.with_edge(object.north);
			west = west.with_edge(object.west);
			joined = joined.with_object(object);
		}
		JoinedWalkFacts {
			low_fence: north.counts_as_hoppable() || west.counts_as_hoppable(),
			..joined
		}
	}

	fn with_object(
		self,
		object: WalkFacts,
	) -> JoinedWalkFacts {
		JoinedWalkFacts {
			solid: self.solid || object.solid,
			solid_trans: self.solid_trans || object.solid_trans,
			low_fence: false,
			window_north: self.window_north || object.north.window,
			window_west: self.window_west || object.west.window,
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn edge(
		collides: bool,
		low_fence: bool,
	) -> EdgeWalk {
		EdgeWalk {
			collides,
			low_fence,
			..EdgeWalk::default()
		}
	}

	fn piece(
		north: EdgeWalk,
		west: EdgeWalk,
	) -> WalkFacts {
		WalkFacts {
			north,
			west,
			..WalkFacts::default()
		}
	}

	fn railing_north() -> WalkFacts {
		piece(edge(true, true), EdgeWalk::default())
	}

	fn wall_north() -> WalkFacts {
		piece(edge(true, false), EdgeWalk::default())
	}

	fn railing_west() -> WalkFacts {
		piece(EdgeWalk::default(), edge(true, true))
	}

	fn wall_west() -> WalkFacts {
		piece(EdgeWalk::default(), edge(true, false))
	}

	#[test]
	fn a_low_fence_alone_on_an_edge_counts() {
		assert!(JoinedWalkFacts::of_objects([railing_north()]).low_fence);
		assert!(JoinedWalkFacts::of_objects([railing_west()]).low_fence);
	}

	#[test]
	fn a_wall_on_the_same_edge_takes_the_low_fence_away_in_either_order() {
		assert!(!JoinedWalkFacts::of_objects([wall_north(), railing_north()]).low_fence);
		assert!(!JoinedWalkFacts::of_objects([railing_north(), wall_north()]).low_fence);
		assert!(!JoinedWalkFacts::of_objects([wall_west(), railing_west()]).low_fence);
	}

	#[test]
	fn a_wall_on_the_other_edge_leaves_the_low_fence() {
		assert!(JoinedWalkFacts::of_objects([wall_west(), railing_north()]).low_fence);
		assert!(JoinedWalkFacts::of_objects([wall_north(), railing_west()]).low_fence);
	}

	#[test]
	fn a_low_fence_on_each_edge_beside_a_wall_on_one_keeps_the_other() {
		assert!(JoinedWalkFacts::of_objects([wall_north(), railing_north(), railing_west()]).low_fence);
	}

	#[test]
	fn a_hoppable_chair_that_collides_beside_a_wall_on_its_edge_has_no_low_fence() {
		let chair = WalkFacts {
			solid_trans: true,
			north: edge(true, true),
			..WalkFacts::default()
		};
		let joined = JoinedWalkFacts::of_objects([wall_north(), chair]);
		assert!(joined.solid_trans);
		assert!(!joined.low_fence);
	}
}
