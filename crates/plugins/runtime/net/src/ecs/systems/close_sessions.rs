//! Ends the sessions that are done: a refused client is disconnected after it has been sent what was queued, and the account is freed.

use pz_entities::Resources;
use pz_entities::hecs::{Entity, World};

use crate::ecs::components::{ClientAddress, Leaving, PlayerName};
use crate::ecs::resources::link::RakNetLink;
use crate::ecs::resources::net_clock::NetClock;
use crate::ecs::resources::net_events::NetEvents;
use crate::ecs::resources::sessions::Sessions;
use crate::types::account_book::AccountBook;
use crate::types::events::{LeftReason, ServerEvent, ServerEventKind};

/// An exclusive system, because it removes entities at once: the session of a client that left is gone before the next tick looks for it.
pub fn close_sessions(
	world: &mut World,
	resources: &Resources,
) {
	let finished: Vec<(Entity, std::net::SocketAddrV4, LeftReason)> = world
		.query_mut::<(Entity, &ClientAddress, &Leaving)>()
		.into_iter()
		.filter_map(|(entity, address, leaving)| {
			leaving.0.map(|reason| (entity, address.0, reason))
		})
		.collect();
	if finished.is_empty() {
		return;
	}
	let now = resources.read::<NetClock>().map_or(0, |clock| clock.now());
	let mut link = resources.write::<RakNetLink>().expect("the link resource");
	let mut accounts = resources.write::<AccountBook>().expect("the account book");
	let mut sessions = resources.write::<Sessions>().expect("the sessions resource");
	let mut log = resources.write::<NetEvents>().expect("the events resource");
	for (entity, client, reason) in finished {
		if reason == LeftReason::Removed {
			link.0.disconnect(client, now);
		}
		if let Ok(name) = world.get::<&PlayerName>(entity)
			&& let Some(user) = &name.0
		{
			accounts.release(user);
		}
		let _ = world.despawn(entity);
		sessions.0.remove(&client);
		log.record(ServerEvent {
			client,
			kind: ServerEventKind::Left(reason),
		});
	}
}
