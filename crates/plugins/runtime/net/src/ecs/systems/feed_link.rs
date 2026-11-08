//! Gives the datagrams in the inbox to the link.

use pz_entities::{Res, ResMut};

use crate::ecs::resources::datagrams::Datagrams;
use crate::ecs::resources::link::RakNetLink;
use crate::ecs::resources::net_clock::NetClock;

/// Hands each received datagram to the link in the order it arrived and empties the inbox.
pub fn feed_link(
	mut link: ResMut<RakNetLink>,
	mut datagrams: ResMut<Datagrams>,
	clock: Res<NetClock>,
) {
	for (from, bytes) in datagrams.inbox.drain(..) {
		link.0.handle_datagram(clock.now(), from, &bytes);
	}
}
