//! What the collision reads of the world.

use super::blocker::Blocker;
use super::cell::Cell;

/// What the collision reads of the world, for one level.
pub trait CollisionView {
	/// What blocks walking across the edge between two side-neighbouring squares, if anything (PK2). The edge is the same from both
	/// sides.
	fn edge_blocker(
		&self,
		from: Cell,
		to: Cell,
	) -> Option<Blocker>;

	/// Whether the square cannot be entered at all (PK2): not loaded, solid, or filled by furniture.
	fn square_blocked(
		&self,
		at: Cell,
	) -> bool;
}
