//! Whether the mouse's own pointer is hidden (spec render.aimring.pointer.hidden.001, AR20).

use pz_options::AimMarkerOptions;

/// The pointer is hidden while the local player aims, when the ring option is on, the player did not ask to keep the pointer while aiming
/// and no interface window is under the pointer.
pub fn pointer_is_hidden(
	aiming: bool,
	options: &AimMarkerOptions,
	interface_under_pointer: bool,
) -> bool {
	aiming
		&& options.iso_cursor != 0
		&& !options.show_cursor_while_aiming
		&& !interface_under_pointer
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn aiming_with_the_defaults_hides_the_pointer() {
		assert!(pointer_is_hidden(true, &AimMarkerOptions::default(), false));
	}

	#[test]
	fn not_aiming_shows_it_at_once() {
		assert!(!pointer_is_hidden(false, &AimMarkerOptions::default(), false));
	}

	#[test]
	fn the_ring_option_off_keeps_the_pointer() {
		let off = AimMarkerOptions {
			iso_cursor: 0,
			..AimMarkerOptions::default()
		};
		assert!(!pointer_is_hidden(true, &off, false));
	}

	#[test]
	fn the_option_to_show_it_while_aiming_keeps_it() {
		let shown = AimMarkerOptions {
			show_cursor_while_aiming: true,
			..AimMarkerOptions::default()
		};
		assert!(!pointer_is_hidden(true, &shown, false));
	}

	#[test]
	fn an_interface_window_under_the_pointer_keeps_it() {
		assert!(!pointer_is_hidden(true, &AimMarkerOptions::default(), true));
	}
}
