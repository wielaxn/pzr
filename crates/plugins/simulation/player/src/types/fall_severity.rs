//! How hard a fall is, by the speed it has.

/// How hard a fall is by its speed (player-traversal TF2): `None` before damage starts, then light, hard, severe and lethal. The animation
/// reads it as the variable `FallSpeedSeverity`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum FallSeverity {
	None,
	Light,
	Hard,
	Severe,
	Lethal,
}
