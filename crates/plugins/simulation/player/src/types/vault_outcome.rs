//! How a fence vault comes out.

/// How a fence vault comes out (player-traversal TV6). The outcomes that need a rope or a fall are not made yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VaultOutcome {
	/// The character goes over and lands on its feet.
	Success,
	/// The far square holds a counter: the shorter clip, no real vault.
	Obstacle,
	/// The stumble: the character goes over and lands on its knees.
	Fall,
}
