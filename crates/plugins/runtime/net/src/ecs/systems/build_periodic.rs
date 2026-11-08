//! Makes the bodies of the repeating packets that came due.

use pz_entities::{In, Res};
use pz_protocol::Message;
use pz_protocol::messages::zombies::ZombieList;

use crate::ecs::handoffs::{PeriodicDue, PeriodicReplies};
use crate::ecs::resources::content_source::ContentSource;
use crate::ecs::resources::net_clock::{NetClock, WorldStarted};
use crate::logic::content_packets::clock_sync;
use crate::logic::schedule::Source;
use crate::types::reply::{Reply, ReplyKind};

/// The clock sync comes from the world clock, the zombie list is empty (the stub has no zombies), and every other repeating packet is
/// the content's body for its type; a type the content has no body for is not sent.
pub fn build_periodic(
	due: In<PeriodicDue>,
	content: Res<ContentSource>,
	clock: Res<NetClock>,
	started: Res<WorldStarted>,
) -> PeriodicReplies {
	let mut replies = Vec::new();
	for (client, periodic) in &due.0 {
		let kind = match periodic.source {
			Source::ClockSync => ReplyKind::Message(
				periodic.type_id,
				Message::ClockSync(clock_sync(clock.now(), started.0)),
			),
			Source::EmptyZombieList => ReplyKind::Message(
				periodic.type_id,
				Message::ZombieList(ZombieList {
					owned: Vec::new(),
				}),
			),
			Source::Content => match content.source().periodic_body(periodic.type_id) {
				Some(body) => ReplyKind::Body(periodic.type_id, body.to_vec()),
				None => continue,
			},
		};
		replies.push(Reply {
			client: *client,
			kind,
		});
	}
	PeriodicReplies(replies)
}
