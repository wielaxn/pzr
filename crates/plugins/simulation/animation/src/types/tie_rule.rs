//! How the points of a blend field's outline that the comparison cannot tell apart are put in order.

/// The order of outline points that tie in the comparison (animation-state AS39 a, c). The original's order is that of an unordered set and
/// differs from one game start to the next; ours is drawn once per node file, or pinned by the setting that lets a harness play a stock
/// capture's variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TieRule {
	/// A random order drawn from this seed: the one draw of a node file (AS39 c).
	Drawn(u64),
	/// The point farther along the field (the greater y, then the greater x) first. The idle blend's variant X.
	FarthestFirst,
	/// The point nearer the origin (the smaller y, then the smaller x) first. The idle blend's variant Y.
	NearestFirst,
}
