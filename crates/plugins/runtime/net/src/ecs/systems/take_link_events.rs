//! Takes what the link noticed: clients connected, packets, clients gone.

use pz_entities::ResMut;

use crate::ecs::handoffs::LinkEvents;
use crate::ecs::resources::link::RakNetLink;

/// Pops every event the link has, oldest first.
pub fn take_link_events(mut link: ResMut<RakNetLink>) -> LinkEvents {
	let mut events = Vec::new();
	while let Some(event) = link.0.pop_event() {
		events.push(event);
	}
	LinkEvents(events)
}
