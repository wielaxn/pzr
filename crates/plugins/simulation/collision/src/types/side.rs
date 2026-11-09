//! A side of a square.

/// A side of a square.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
	North,
	South,
	West,
	East,
}
