//! Runs the link's timers: resends, delayed acknowledgements, pings and the silence timeout.

use pz_entities::{Res, ResMut};

use crate::ecs::resources::link::RakNetLink;
use crate::ecs::resources::net_clock::NetClock;

/// Advances the link to the time of the tick, which also puts what was queued into datagrams.
pub fn step_link(
	mut link: ResMut<RakNetLink>,
	clock: Res<NetClock>,
) {
	// pzr:dev D038 link timeouts are raised at the end of a tick and seen one tick later than in the earlier server
	link.0.update(clock.now());
}
