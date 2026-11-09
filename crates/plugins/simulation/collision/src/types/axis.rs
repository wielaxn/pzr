//! The two axes of a step.

/// Which axis is tried first when both are blocked (PK1: the favoured axis alternates update by update).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
	Across,
	Down,
}

impl Axis {
	/// The other axis.
	pub fn other(self) -> Axis {
		match self {
			Axis::Across => Axis::Down,
			Axis::Down => Axis::Across,
		}
	}
}
