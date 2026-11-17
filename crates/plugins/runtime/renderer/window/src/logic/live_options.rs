//! What the options screens change that the window loop follows while it runs: how the loop is paced (the wait for the display's refresh and the
//! frame cap) and the window the screens asked for (its size and whether it is full screen or has no border).

use pz_platform::{Window, WindowMode, WindowResolution};

/// How the options pace the loop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pacing {
	/// `vsync`: the present call waits for the display's refresh.
	pub vsync: bool,
	/// The most passes of the loop a second (the frame rate lock); 0 for none.
	pub frame_limit: u32,
}

impl Pacing {
	/// The stock's defaults: no wait for the refresh, the frame rate locked at 60.
	pub const STOCK: Pacing = Pacing {
		vsync: false,
		frame_limit: 60,
	};
}

/// The frame limit a pass is held to: a limit given on the command line stands over the option.
pub fn frame_limit(command_line: u32, pacing: Option<Pacing>) -> u32 {
	if command_line > 0 {
		return command_line;
	}
	pacing.map_or(0, |pacing| pacing.frame_limit)
}

/// Whether the present call waits for the display's refresh: `--no-vsync` stands over the option, and a run with no option screens waits.
pub fn waits_for_refresh(no_vsync_flag: bool, pacing: Option<Pacing>) -> bool {
	!no_vsync_flag && pacing.is_none_or(|pacing| pacing.vsync)
}

/// A window the options screen asked for (`setResolution`, `setResolutionAndFullScreen`, `setWindowed`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowRequest {
	pub width: u32,
	pub height: u32,
	/// `fullScreen`: the window takes the display over.
	pub full_screen: bool,
	/// `borderless`: a window without a frame (a window, not a full screen).
	pub borderless: bool,
}

impl WindowRequest {
	/// The mode the window is put in.
	pub fn mode(&self) -> WindowMode {
		if self.full_screen {
			WindowMode::Fullscreen
		} else {
			WindowMode::Windowed
		}
	}

	/// Brings a window's configuration to what was asked: the size, the mode and the frame.
	pub fn apply_to(&self, window: &mut Window) {
		window.resolution = WindowResolution {
			width: self.width,
			height: self.height,
		};
		window.mode = self.mode();
		window.decorations = !(self.borderless && !self.full_screen);
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const REQUEST: WindowRequest = WindowRequest {
		width: 1024,
		height: 768,
		full_screen: false,
		borderless: false,
	};

	#[test]
	fn a_limit_of_the_command_line_stands_over_the_option() {
		assert_eq!(frame_limit(30, Some(Pacing::STOCK)), 30);
		assert_eq!(frame_limit(0, Some(Pacing::STOCK)), 60);
		assert_eq!(frame_limit(0, None), 0);
	}

	#[test]
	fn the_wait_for_the_refresh_follows_the_option_unless_the_flag_forbids_it() {
		assert!(!waits_for_refresh(false, Some(Pacing::STOCK)));
		let waiting = Pacing {
			vsync: true,
			..Pacing::STOCK
		};
		assert!(waits_for_refresh(false, Some(waiting)));
		assert!(!waits_for_refresh(true, Some(waiting)));
		assert!(waits_for_refresh(false, None));
	}

	#[test]
	fn a_window_request_sets_the_size_the_mode_and_the_frame() {
		let mut window = Window::default();
		REQUEST.apply_to(&mut window);
		assert_eq!(
			(window.resolution.width, window.resolution.height),
			(1024, 768)
		);
		assert_eq!(window.mode, WindowMode::Windowed);
		assert!(window.decorations);
		let borderless = WindowRequest {
			borderless: true,
			..REQUEST
		};
		borderless.apply_to(&mut window);
		assert!(!window.decorations);
		let full = WindowRequest {
			full_screen: true,
			borderless: true,
			..REQUEST
		};
		full.apply_to(&mut window);
		assert_eq!(window.mode, WindowMode::Fullscreen);
		assert!(window.decorations, "a full screen has no frame to take off");
	}
}
