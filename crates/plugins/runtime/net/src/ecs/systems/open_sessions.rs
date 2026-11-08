//! Makes a session entity for each client that finished the connected handshake, and marks the sessions of clients that went.

use pz_entities::Resources;
use pz_entities::hecs::World;

use crate::ecs::components::{
	ClientAddress, Leaving, LoginPhase, PeriodicSchedule, PlayerName, PlayerPosition, PlayerSlot,
};
use crate::ecs::handoffs::LinkEvents;
use crate::ecs::resources::net_clock::NetClock;
use crate::ecs::resources::net_events::NetEvents;
use crate::ecs::resources::sessions::Sessions;
use crate::logic::schedule::Schedule;
use crate::logic::transport::PeerEvent;
use crate::types::events::{LeftReason, ServerEvent, ServerEventKind, ServerPhase};

/// An exclusive system: the packets of a client that connects are handled in the same tick, so its entity has to exist before the next
/// system runs, not at the boundary.
pub fn open_sessions(
	world: &mut World,
	resources: &Resources,
) {
	let Some(events) = resources.handoff::<LinkEvents>() else {
		return;
	};
	let now = resources.read::<NetClock>().map_or(0, |clock| clock.now());
	let mut sessions = resources.write::<Sessions>().expect("the sessions resource");
	let mut log = resources.write::<NetEvents>().expect("the events resource");
	for (client, event) in &events.0 {
		match event {
			PeerEvent::Connected => {
				let entity = world.spawn((
					ClientAddress(*client),
					LoginPhase(ServerPhase::AwaitingLogin),
					PlayerName::default(),
					PlayerSlot::default(),
					PlayerPosition::default(),
					PeriodicSchedule(Schedule::new(now)),
					Leaving::default(),
				));
				sessions.0.insert(*client, entity);
				log.record(ServerEvent {
					client: *client,
					kind: ServerEventKind::Connected,
				});
			}
			PeerEvent::Disconnected => leave(world, &sessions, *client, LeftReason::Disconnected),
			PeerEvent::TimedOut => leave(world, &sessions, *client, LeftReason::TimedOut),
			PeerEvent::Game {
				..
			} => {}
		}
	}
}

fn leave(
	world: &mut World,
	sessions: &Sessions,
	client: std::net::SocketAddrV4,
	reason: LeftReason,
) {
	let Some(entity) = sessions.0.get(&client) else {
		return;
	};
	if let Ok(mut leaving) = world.get::<&mut Leaving>(*entity) {
		leaving.0 = Some(reason);
	}
}
