//! The sandbox options the clock reads.

/// Where the clock's start options come from: the sandbox option sets implement this where the options are read, and tests implement
/// it over a plain list. An option the source does not have, or that has another type, answers `None` and the clock keeps its value.
pub trait StartOptions {
	/// A whole-number or choice sandbox option.
	fn sandbox_whole(
		&self,
		name: &str,
	) -> Option<i64>;
}
