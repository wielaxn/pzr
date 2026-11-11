//! Pump stage, second: the queued events are handed to the world as raw input, typed text, window events and window state.

use std::sync::{RwLockReadGuard, RwLockWriteGuard};

use pz_entities::Resources;
use pz_entities::hecs::{Entity, World};
use pz_input::{ResourceInputClock, ResourceRawInput, ResourceTextInput};

use crate::ecs::components::window::Window;
use crate::ecs::components::window_handle::WindowHandle;
use crate::ecs::resources::loop_control::LoopControl;
use crate::ecs::resources::platform_queue::PlatformQueue;
use crate::ecs::resources::sdl_backend::SdlBackend;
use crate::ecs::resources::window_events::WindowEvents;
use crate::logic::raw_events::{raw_events_of, releases_for_held_inputs};
use crate::logic::sdl_platform::QueuedEvent;
use crate::types::event::InputKind;
use crate::types::window_event::WindowEvent;

/// What the flush writes to.
struct Targets<'r> {
	raw_input: RwLockWriteGuard<'r, ResourceRawInput>,
	text: RwLockWriteGuard<'r, ResourceTextInput>,
	window_events: RwLockWriteGuard<'r, WindowEvents>,
	control: RwLockWriteGuard<'r, LoopControl>,
	now_ms: f64,
}

pub fn event_flush(
	world: &mut World,
	resources: &Resources,
) {
	let (Some(mut queue), Some(raw_input), Some(text), Some(window_events), Some(control)) = (
		resources.write::<PlatformQueue>(),
		resources.write::<ResourceRawInput>(),
		resources.write::<ResourceTextInput>(),
		resources.write::<WindowEvents>(),
		resources.write::<LoopControl>(),
	) else {
		return;
	};
	let now_ms = resources.read::<ResourceInputClock>().map_or(0.0, |clock| clock.now_ms);
	let mut targets = Targets {
		raw_input,
		text,
		window_events,
		control,
		now_ms,
	};
	targets.window_events.events.clear();
	targets.text.typed.clear();
	targets.text.repeated_keys.clear();
	let backend: Option<RwLockReadGuard<'_, SdlBackend>> = resources.read::<SdlBackend>();
	for queued in std::mem::take(&mut queue.events) {
		let window = window_entity(backend.as_deref(), &queued);
		route(world, &mut targets, &queued.event.kind, window);
	}
}

fn window_entity(
	backend: Option<&SdlBackend>,
	queued: &QueuedEvent,
) -> Option<Entity> {
	let sdl_id = queued.sdl_window?;
	backend?.platform().entity_of(sdl_id)
}

fn route(
	world: &mut World,
	targets: &mut Targets<'_>,
	kind: &InputKind,
	window: Option<Entity>,
) {
	targets.raw_input.events.extend(raw_events_of(kind, targets.now_ms, window));
	match kind {
		InputKind::Text(typed) => targets.text.typed.push(typed.clone()),
		InputKind::Key {
			key: Some(key),
			pressed: true,
			repeat: true,
			..
		} => targets.text.repeated_keys.push(*key),
		InputKind::Resized {
			width,
			height,
		} => {
			change_window(world, window, |config| {
				config.resolution.width = *width;
				config.resolution.height = *height;
			});
			targets.window_events.events.push(WindowEvent::Resized {
				window,
				width: *width,
				height: *height,
			});
		}
		// pzr:dev D014 a close request stops the loop and is reported as a window event
		InputKind::CloseRequested => {
			targets.control.stop_requested = true;
			targets.window_events.events.push(WindowEvent::CloseRequested {
				window,
			});
		}
		InputKind::Exposed => targets.window_events.events.push(WindowEvent::Exposed {
			window,
		}),
		InputKind::FocusGained => {
			change_window(world, window, |config| config.focused = true);
			targets.window_events.events.push(WindowEvent::FocusGained {
				window,
			});
		}
		InputKind::FocusLost => {
			change_window(world, window, |config| config.focused = false);
			release_held_inputs(targets);
			targets.window_events.events.push(WindowEvent::FocusLost {
				window,
			});
		}
		_ => {}
	}
}

/// Changes the window's configuration as the real window reported it, in both the configuration and the record of what was applied,
/// so the update system does not send the change back.
fn change_window(
	world: &mut World,
	window: Option<Entity>,
	change: impl Fn(&mut Window),
) {
	let Some(entity) = window else {
		return;
	};
	if let Ok((config, handle)) = world.query_one_mut::<(&mut Window, &mut WindowHandle)>(entity) {
		change(config);
		change(&mut handle.applied);
	}
}

// pzr:dev D013 a window that loses focus releases every key and button still held, and a drag ends
/// A window that lost focus gets no release events for the keys and buttons still held, so they are released here.
fn release_held_inputs(targets: &mut Targets<'_>) {
	let held: Vec<_> = targets
		.raw_input
		.active_physical_keys
		.iter()
		.filter(|(_, down)| **down)
		.map(|(key, _)| *key)
		.collect();
	let releases = releases_for_held_inputs(held.into_iter(), targets.now_ms);
	targets.raw_input.events.extend(releases);
}
