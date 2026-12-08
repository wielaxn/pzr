//! One thing the host did to the interface's devices: the unit of the input recorder and of its replay.

/// A change the host made to the mouse or the keyboard, in the order made. Replaying the events of a frame into a fresh [`HostInput`](crate::HostInput) gives the
/// state the frame sampled.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HostEvent {
	/// The pointer moved to the window pixel.
	Pointer(f32, f32),
	ButtonDown(usize),
	ButtonUp(usize),
	/// The wheel turned by the notches.
	Wheel(i32),
	KeyDown(u16),
	KeyRepeat(u16),
	KeyUp(u16),
	/// A character was typed.
	Char(char),
}
