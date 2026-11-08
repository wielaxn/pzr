//! Takes the datagrams the link made.

use pz_entities::ResMut;

use crate::ecs::resources::datagrams::Datagrams;
use crate::ecs::resources::link::RakNetLink;

/// Moves every datagram the link has into the outbox.
pub fn collect_datagrams(
	mut link: ResMut<RakNetLink>,
	mut datagrams: ResMut<Datagrams>,
) {
	while let Some(datagram) = link.0.pop_datagram() {
		datagrams.outbox.push_back(datagram);
	}
}
