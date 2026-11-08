//! Finds the repeating packets that came due.

use pz_entities::{Filled, Local, Query, Res};

use crate::ecs::components::{ClientAddress, PeriodicSchedule};
use crate::ecs::handoffs::{ClientPackets, LinkEvents, PeriodicDue};
use crate::ecs::resources::net_clock::NetClock;
use crate::types::clock::Millis;

/// When the schedules were last all looked at, what the earliest due time among them was. Nothing is due before it unless a schedule
/// changed since.
pub struct NextLook(Millis);

impl Default for NextLook {
	/// Looks on the first tick.
	fn default() -> Self {
		Self(0)
	}
}

/// Asks each client's schedule what is due now and moves it on by its period (a long stall sends one packet, not a burst).
pub fn raise_periodic(
	mut clients: Query<(&ClientAddress, &mut PeriodicSchedule)>,
	clock: Res<NetClock>,
	events: Filled<LinkEvents>,
	packets: Filled<ClientPackets>,
	mut next_look: Local<NextLook>,
) -> PeriodicDue {
	let now = clock.now();
	// pzr:opt D047 schedules are looked at only when one can be due: the earliest time is kept, and a schedule changes only on a link event or a client packet (net_pump wire digests)
	if now < next_look.0 && !events.any() && !packets.any() {
		return PeriodicDue::default();
	}
	let mut due = Vec::new();
	let mut earliest = Millis::MAX;
	for (address, schedule) in clients.iter() {
		for periodic in schedule.0.take_due(now) {
			due.push((address.0, periodic));
		}
		earliest = earliest.min(schedule.0.next_due().unwrap_or(Millis::MAX));
	}
	next_look.0 = earliest;
	PeriodicDue(due)
}
