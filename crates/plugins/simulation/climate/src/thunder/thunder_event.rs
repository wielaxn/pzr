//! One thunder event, as `OnThunderEvent` hands it to the scripts and the sky.

/// A strike, or a rumble heard without one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThunderEvent {
	pub x: f32,
	pub y: f32,
	pub strike: bool,
	pub lightning: bool,
	pub rumble: bool,
}
