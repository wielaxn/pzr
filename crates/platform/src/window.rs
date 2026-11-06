//! Starting the window library, opening a window, and reading its events.
//!
//! Everything here runs on the main thread, as the window library needs. [`WindowSurface`] is the one piece handed to
//! the renderer: the window handles a graphics API makes its surface from.

// The only unsafe code of the crate: two marker impls for `WindowSurface`, with the reason at each.
#![allow(unsafe_code)]

use std::collections::HashMap;
use std::fmt;
use std::time::Duration;

use raw_window_handle::{
	DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, WindowHandle,
};
use sdl3::EventPump;
use sdl3::Sdl;
use sdl3::event::Event;
use sdl3::gamepad::Gamepad;
use sdl3::joystick::JoystickId;

use crate::convert::convert_event;
use crate::event::InputEvent;

/// Why the platform could not start or open a window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlatformError(pub String);

impl fmt::Display for PlatformError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.write_str(&self.0)
	}
}

impl std::error::Error for PlatformError {}

fn failed(what: &str, reason: impl fmt::Display) -> PlatformError {
	PlatformError(format!("{what}: {reason}"))
}

/// What the new window should be like.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowOptions {
	pub title: String,
	/// The drawing area's size in pixels.
	pub width: u32,
	pub height: u32,
	pub resizable: bool,
}

/// The started window library: the event queue and the open gamepads.
pub struct Platform {
	sdl: Sdl,
	pump: EventPump,
	gamepad_subsystem: sdl3::GamepadSubsystem,
	/// Gamepads only send events while they are open, so each is held here until it is unplugged.
	open_gamepads: HashMap<JoystickId, Gamepad>,
}

impl Platform {
	/// Starts the window library with video, events and gamepads. Audio is not started.
	pub fn start() -> Result<Platform, PlatformError> {
		let sdl = sdl3::init().map_err(|e| failed("cannot start SDL", e))?;
		let pump = sdl
			.event_pump()
			.map_err(|e| failed("cannot start the event queue", e))?;
		let gamepad_subsystem = sdl
			.gamepad()
			.map_err(|e| failed("cannot start the gamepads", e))?;
		let mut platform = Platform {
			sdl,
			pump,
			gamepad_subsystem,
			open_gamepads: HashMap::new(),
		};
		platform.open_plugged_gamepads();
		Ok(platform)
	}

	/// The name of the video driver in use (`x11`, `wayland`, ...), for logs.
	pub fn video_driver(&self) -> Result<String, PlatformError> {
		let video = self
			.sdl
			.video()
			.map_err(|e| failed("cannot start video", e))?;
		Ok(video.current_video_driver().to_owned())
	}

	/// Opens a window and asks for typed text in it.
	pub fn open_window(&self, options: &WindowOptions) -> Result<Window, PlatformError> {
		let video = self
			.sdl
			.video()
			.map_err(|e| failed("cannot start video", e))?;
		let mut builder = video.window(&options.title, options.width, options.height);
		builder.position_centered();
		if options.resizable {
			builder.resizable();
		}
		let window = builder
			.build()
			.map_err(|e| failed("cannot open the window", e))?;
		video.text_input().start(&window);
		Ok(Window { window })
	}

	/// Every event that arrived since the last call, in order, as events for the first local player.
	pub fn poll_events(&mut self) -> Vec<InputEvent> {
		let raw: Vec<Event> = self.pump.poll_iter().collect();
		self.convert_all(raw)
	}

	/// Like [`Platform::poll_events`], but when none is waiting, sleeps until one arrives or `timeout` has passed: a program with
	/// nothing to draw rests here instead of spinning.
	pub fn wait_events(&mut self, timeout: Duration) -> Vec<InputEvent> {
		let mut raw: Vec<Event> = self.pump.wait_event_timeout(timeout).into_iter().collect();
		raw.extend(self.pump.poll_iter());
		self.convert_all(raw)
	}

	fn convert_all(&mut self, raw: Vec<Event>) -> Vec<InputEvent> {
		raw.iter()
			.inspect(|event| self.keep_gamepads_open(event))
			.filter_map(convert_event)
			.collect()
	}

	fn open_plugged_gamepads(&mut self) {
		for id in self.gamepad_subsystem.gamepads().unwrap_or_default() {
			self.open_gamepad(id);
		}
	}

	fn keep_gamepads_open(&mut self, event: &Event) {
		match event {
			Event::GamepadAdded { which, .. } => self.open_gamepad(*which),
			Event::GamepadRemoved { which, .. } => {
				self.open_gamepads.remove(which);
			}
			_ => {}
		}
	}

	fn open_gamepad(&mut self, id: JoystickId) {
		if let Ok(gamepad) = self.gamepad_subsystem.open(id) {
			self.open_gamepads.insert(id, gamepad);
		}
	}
}

/// An open window.
pub struct Window {
	window: sdl3::video::Window,
}

impl Window {
	/// The drawing area's size in pixels.
	pub fn pixel_size(&self) -> (u32, u32) {
		self.window.size_in_pixels()
	}

	/// Changes the title of the window.
	pub fn set_title(&mut self, title: &str) {
		let _ = self.window.set_title(title);
	}

	/// The handles a graphics API makes a surface from. The surface keeps the window alive for as long as it exists.
	pub fn surface(&self) -> WindowSurface {
		WindowSurface {
			window: self.window.clone(),
		}
	}
}

/// The window handles for a graphics surface. It holds its own reference to the window, so the window cannot be
/// destroyed while a surface made from it is alive.
pub struct WindowSurface {
	window: sdl3::video::Window,
}

// SAFETY: a graphics API asks for these bounds on anything a surface is made from, but only reads the two handles
// while the surface is being made, and drops the value together with the surface. The client makes and drops its
// surface on the thread that owns the window (the main thread) and never moves it elsewhere, which is what the
// window library requires for the window's own calls.
unsafe impl Send for WindowSurface {}
// SAFETY: see the `Send` impl above; no method here mutates the window.
unsafe impl Sync for WindowSurface {}

impl HasWindowHandle for WindowSurface {
	fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
		self.window.window_handle()
	}
}

impl HasDisplayHandle for WindowSurface {
	fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
		self.window.display_handle()
	}
}
