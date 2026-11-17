//! The started window library: the event queue, the open gamepads and the real windows.
//!
//! Everything here runs on the main thread, as the window library needs; the backend resource wraps it so that is checked.

use std::collections::{BTreeMap, HashMap};
use std::time::Duration;

use pz_entities::hecs::Entity;
use sdl3::EventPump;
use sdl3::Sdl;
use sdl3::event::Event;
use sdl3::gamepad::Gamepad;
use sdl3::joystick::JoystickId;

use crate::ecs::components::window::Window;
use crate::logic::convert::convert_event;
use crate::logic::display_modes::modes_by_area;
use crate::logic::surface::WindowSurface;
use crate::types::event::InputEvent;
use crate::types::platform_error::PlatformError;
use crate::types::window_mode::WindowMode;

/// How the pump waits for events.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PumpMode {
	/// Takes what is there and returns.
	#[default]
	Poll,
	/// When nothing is waiting, sleeps until an event arrives or the time has passed: a program with nothing to draw rests here
	/// instead of spinning.
	Wait(Duration),
}

/// An event with the number of the window that received it.
#[derive(Debug, Clone, PartialEq)]
pub struct QueuedEvent {
	pub sdl_window: Option<u32>,
	pub event: InputEvent,
}

/// The window library, started.
pub struct SdlPlatform {
	sdl: Sdl,
	pump: EventPump,
	gamepad_subsystem: sdl3::GamepadSubsystem,
	/// Gamepads only send events while they are open, so each is held here until it is unplugged.
	open_gamepads: HashMap<JoystickId, Gamepad>,
	/// The real windows by their number, with the entity each belongs to.
	windows: BTreeMap<u32, (Entity, sdl3::video::Window)>,
}

impl SdlPlatform {
	/// Starts the window library with video, events and gamepads. Audio is not started.
	pub fn start() -> Result<SdlPlatform, PlatformError> {
		let sdl = sdl3::init().map_err(|e| PlatformError::failed("cannot start SDL", e))?;
		let pump = sdl
			.event_pump()
			.map_err(|e| PlatformError::failed("cannot start the event queue", e))?;
		let gamepad_subsystem =
			sdl.gamepad().map_err(|e| PlatformError::failed("cannot start the gamepads", e))?;
		let mut platform = SdlPlatform {
			sdl,
			pump,
			gamepad_subsystem,
			open_gamepads: HashMap::new(),
			windows: BTreeMap::new(),
		};
		platform.open_plugged_gamepads();
		Ok(platform)
	}

	/// The name of the video driver in use (`x11`, `wayland`, ...), for logs.
	pub fn video_driver(&self) -> Result<String, PlatformError> {
		let video = self.sdl.video().map_err(|e| PlatformError::failed("cannot start video", e))?;
		Ok(video.current_video_driver().to_owned())
	}

	/// Every event that arrived, in order, with the window each came to.
	pub fn pump_events(
		&mut self,
		mode: PumpMode,
	) -> Vec<QueuedEvent> {
		let mut raw: Vec<Event> = Vec::new();
		if let PumpMode::Wait(timeout) = mode {
			raw.extend(self.pump.wait_event_timeout(timeout));
		}
		raw.extend(self.pump.poll_iter());
		raw.iter()
			.inspect(|event| self.keep_gamepads_open(event))
			.filter_map(|event| {
				convert_event(event).map(|converted| QueuedEvent {
					sdl_window: event.get_window_id(),
					event: converted,
				})
			})
			.collect()
	}

	/// Opens the real window of an entity and asks for typed text in it. Returns the window's number.
	pub fn create_window(
		&mut self,
		entity: Entity,
		config: &Window,
	) -> Result<u32, PlatformError> {
		let video = self.sdl.video().map_err(|e| PlatformError::failed("cannot start video", e))?;
		let mut builder =
			video.window(&config.title, config.resolution.width, config.resolution.height);
		match config.position {
			Some((x, y)) => builder.position(x, y),
			None => builder.position_centered(),
		};
		if config.resizable {
			builder.resizable();
		}
		if !config.decorations {
			builder.borderless();
		}
		if config.maximized {
			builder.maximized();
		}
		let mut window =
			builder.build().map_err(|e| PlatformError::failed("cannot open the window", e))?;
		video.text_input().start(&window);
		if config.mode.is_fullscreen() {
			let _ = window.set_fullscreen(true);
		}
		self.sdl.mouse().set_relative_mouse_mode(&window, config.mouse_captured);
		if !config.cursor_visible {
			self.sdl.mouse().show_cursor(false);
		}
		let id = window.id();
		self.windows.insert(id, (entity, window));
		Ok(id)
	}

	/// Brings the real window from the configuration it had to the one it should have; only what differs is touched.
	pub fn apply_changes(
		&mut self,
		sdl_id: u32,
		from: &Window,
		to: &Window,
	) {
		let Some((_, window)) = self.windows.get_mut(&sdl_id) else {
			return;
		};
		if from.title != to.title {
			let _ = window.set_title(&to.title);
		}
		if from.decorations != to.decorations {
			window.set_bordered(to.decorations);
		}
		let mode_changed = from.mode != to.mode
			|| (to.mode == WindowMode::Fullscreen && from.resolution != to.resolution);
		if mode_changed {
			set_window_mode(window, to);
		}
		// a window that leaves a full screen takes the size it was asked for after the mode has changed back
		if to.mode == WindowMode::Windowed && (from.resolution != to.resolution || mode_changed) {
			let _ = window.set_size(to.resolution.width, to.resolution.height);
		}
		apply_window_state(window, from, to);
		if from.mouse_captured != to.mouse_captured {
			self.sdl.mouse().set_relative_mouse_mode(window, to.mouse_captured);
		}
		if from.cursor_confined != to.cursor_confined {
			window.set_mouse_grab(to.cursor_confined);
		}
		if from.cursor_visible != to.cursor_visible {
			self.sdl.mouse().show_cursor(to.cursor_visible);
		}
		if to.flash_request {
			let _ = window.flash(sdl3::video::FlashOperation::UntilFocused);
		}
	}

	/// Closes the real windows whose number is not in `alive`.
	pub fn close_windows_except(
		&mut self,
		alive: &[u32],
	) {
		self.windows.retain(|id, _| alive.contains(id));
	}

	/// The entity a real window belongs to.
	pub fn entity_of(
		&self,
		sdl_id: u32,
	) -> Option<Entity> {
		self.windows.get(&sdl_id).map(|(entity, _)| *entity)
	}

	/// The drawing area's size in pixels.
	pub fn pixel_size(
		&self,
		entity: Entity,
	) -> Option<(u32, u32)> {
		self.window_of(entity).map(|window| window.size_in_pixels())
	}

	/// The handles a graphics API makes a surface from.
	pub fn surface(
		&self,
		entity: Entity,
	) -> Option<WindowSurface> {
		self.window_of(entity).map(|window| WindowSurface::new(window.clone()))
	}

	fn window_of(
		&self,
		entity: Entity,
	) -> Option<&sdl3::video::Window> {
		self.windows.values().find(|(owner, _)| *owner == entity).map(|(_, window)| window)
	}

	fn open_plugged_gamepads(&mut self) {
		for id in self.gamepad_subsystem.gamepads().unwrap_or_default() {
			self.open_gamepad(id);
		}
	}

	fn keep_gamepads_open(
		&mut self,
		event: &Event,
	) {
		match event {
			Event::GamepadAdded {
				which,
				..
			} => self.open_gamepad(*which),
			Event::GamepadRemoved {
				which,
				..
			} => {
				self.open_gamepads.remove(which);
			}
			_ => {}
		}
	}

	fn open_gamepad(
		&mut self,
		id: JoystickId,
	) {
		if let Ok(gamepad) = self.gamepad_subsystem.open(id) {
			self.open_gamepads.insert(id, gamepad);
		}
	}
}

/// The video modes of the primary display the options screens list: each size once, the smallest picture first. It starts the window library for the
/// look and lets it go again, so it can run before the window exists (the interface builds its option screens when it boots); empty when there is no display.
pub fn primary_display_modes() -> Vec<(u32, u32)> {
	let Ok(sdl) = sdl3::init() else {
		return Vec::new();
	};
	let Ok(video) = sdl.video() else {
		return Vec::new();
	};
	let Ok(display) = video.get_primary_display() else {
		return Vec::new();
	};
	let modes = display.get_fullscreen_modes().unwrap_or_default();
	modes_by_area(
		modes.iter().filter_map(|mode| Some((u32::try_from(mode.w).ok()?, u32::try_from(mode.h).ok()?))),
	)
}

/// Puts the window in the mode the configuration names: a full screen of the display's own picture (borderless), a full screen that takes the
/// display over at the size the configuration asks for when the display lists it (exclusive), or a window.
fn set_window_mode(
	window: &mut sdl3::video::Window,
	to: &Window,
) {
	let exclusive = (to.mode == WindowMode::Fullscreen)
		.then(|| exclusive_mode_for(window, to.resolution.width, to.resolution.height))
		.flatten();
	let _ = window.set_display_mode(exclusive);
	let _ = window.set_fullscreen(to.mode != WindowMode::Windowed);
}

/// The display's mode of exactly this size with the highest refresh rate, when it lists one.
fn exclusive_mode_for(
	window: &sdl3::video::Window,
	width: u32,
	height: u32,
) -> Option<sdl3::video::DisplayMode> {
	let display = window.get_display().ok()?;
	let modes = display.get_fullscreen_modes().ok()?;
	let (width, height) = (i32::try_from(width).ok()?, i32::try_from(height).ok()?);
	modes
		.into_iter()
		.filter(|mode| mode.w == width && mode.h == height)
		.max_by(|a, b| a.refresh_rate.total_cmp(&b.refresh_rate))
}

/// Maximised, minimised or restored, as the configuration says.
fn apply_window_state(
	window: &mut sdl3::video::Window,
	from: &Window,
	to: &Window,
) {
	if from.maximized == to.maximized && from.minimized == to.minimized {
		return;
	}
	if to.maximized {
		window.maximize();
	} else if to.minimized {
		window.minimize();
	} else {
		window.restore();
	}
}
