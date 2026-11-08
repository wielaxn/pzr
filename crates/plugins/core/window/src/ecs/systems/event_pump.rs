//! Pump stage, first: the window library's events are taken into the queue. Exclusive, so it runs on the main thread.

use pz_entities::Resources;
use pz_entities::hecs::World;

use crate::ecs::resources::platform_queue::PlatformQueue;
use crate::ecs::resources::pump_mode::ResourcePumpMode;
use crate::ecs::resources::sdl_backend::SdlBackend;

/// Polls the window library, or waits for an event when the loop allows it. Does nothing when no backend was started.
pub fn event_pump(
	_world: &mut World,
	resources: &Resources,
) {
	let Some(mut backend) = resources.write::<SdlBackend>() else {
		return;
	};
	let mode =
		resources.read::<ResourcePumpMode>().map(|pump_mode| pump_mode.mode).unwrap_or_default();
	// pzr:opt D008 an idle window waits for events instead of polling; the events delivered are the same (client_window)
	let events = backend.platform_mut().pump_events(mode);
	if let Some(mut queue) = resources.write::<PlatformQueue>() {
		queue.events.extend(events);
	}
}
