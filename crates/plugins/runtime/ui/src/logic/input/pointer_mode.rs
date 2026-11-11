//! The three modes of the window's pointer (spec/ui/widgets-java.md V11, spec/ui/windows-and-widgets.md W6).

/// How the operating system's pointer is treated this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointerMode {
	/// The operating system draws the pointer.
	Shown,
	/// No pointer is drawn: the pointer-visible flag is off.
	Hidden,
	/// The pointer is confined to the window and the engine draws it itself (the option `lockCursorToWindow`), whatever the flag.
	Captured,
}

/// The mode the flag and the option give (V11).
pub fn pointer_mode(
	visible_flag: bool,
	lock_to_window: bool,
) -> PointerMode {
	if lock_to_window {
		PointerMode::Captured
	} else if visible_flag {
		PointerMode::Shown
	} else {
		PointerMode::Hidden
	}
}

/// Whether the engine draws the pointer picture after the interface: in the captured mode, while the flag is on (G13).
pub fn engine_draws_pointer(
	visible_flag: bool,
	lock_to_window: bool,
) -> bool {
	lock_to_window && visible_flag
}

/// Whether the operating system's own pointer is on screen: only in the shown mode.
pub fn os_pointer_visible(mode: PointerMode) -> bool {
	mode == PointerMode::Shown
}

/// Keeps a pointer position inside a window of `size` pixels, as the captured mode does each frame (V11).
pub fn confine_to_window(
	pointer: (f32, f32),
	size: (u32, u32),
) -> (f32, f32) {
	(pointer.0.clamp(0.0, size.0 as f32), pointer.1.clamp(0.0, size.1 as f32))
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_lock_option_decides_whatever_the_flag_says() {
		assert_eq!(pointer_mode(true, false), PointerMode::Shown);
		assert_eq!(pointer_mode(false, false), PointerMode::Hidden);
		assert_eq!(pointer_mode(false, true), PointerMode::Captured);
		assert_eq!(pointer_mode(true, true), PointerMode::Captured);
	}

	#[test]
	fn the_engine_draws_the_pointer_only_when_captured_and_visible() {
		assert!(engine_draws_pointer(true, true));
		assert!(!engine_draws_pointer(false, true));
		assert!(!engine_draws_pointer(true, false));
		assert!(
			os_pointer_visible(PointerMode::Shown) && !os_pointer_visible(PointerMode::Captured)
		);
	}

	#[test]
	fn a_captured_pointer_stays_inside_the_window() {
		assert_eq!(confine_to_window((-5.0, 900.0), (1280, 720)), (0.0, 720.0));
		assert_eq!(confine_to_window((100.0, 100.0), (1280, 720)), (100.0, 100.0));
	}
}
