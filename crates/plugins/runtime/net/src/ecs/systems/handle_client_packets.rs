//! The server's half of every client's session: the login script and the first minutes in the world, applied to the packets that came
//! in this tick in the order they arrived.

use pz_entities::{In, Query, Res, ResMut};

use crate::ecs::components::{
	ClientAddress, Leaving, LoginPhase, PeriodicSchedule, PlayerName, PlayerPosition, PlayerSlot,
};
use crate::ecs::handoffs::{ClientPackets, Replies};
use crate::ecs::resources::content_source::ContentSource;
use crate::ecs::resources::net_clock::NetClock;
use crate::ecs::resources::net_events::NetEvents;
use crate::ecs::resources::sessions::Sessions;
use crate::logic::script::{ScriptEnv, Standing, Talk};
use crate::types::account_book::AccountBook;
use crate::types::options::ServerOptions;

type SessionParts<'a> = (
	&'a ClientAddress,
	&'a mut LoginPhase,
	&'a mut PlayerName,
	&'a mut PlayerSlot,
	&'a mut PlayerPosition,
	&'a mut PeriodicSchedule,
	&'a mut Leaving,
);

/// Runs the script's rules for each packet. The answers go out in the order of the requests; what needs the content is left as a question
/// for the content builder. Packets of a client that has no session are dropped.
#[allow(clippy::too_many_arguments)]
pub fn handle_client_packets(
	packets: In<ClientPackets>,
	mut sessions_query: Query<SessionParts<'static>>,
	sessions: Res<Sessions>,
	options: Res<ServerOptions>,
	mut accounts: ResMut<AccountBook>,
	content: Res<ContentSource>,
	mut log: ResMut<NetEvents>,
	clock: Res<NetClock>,
) -> Replies {
	let mut replies = Vec::new();
	let mut events = Vec::new();
	let mut view = sessions_query.view();
	for packet in &packets.0 {
		let Some(entity) = sessions.0.get(&packet.client) else {
			continue;
		};
		let Some((_, phase, name, slot, position, schedule, leaving)) = view.get_mut(*entity)
		else {
			continue;
		};
		let standing = Standing {
			phase: &mut phase.0,
			user: &mut name.0,
			slot: &mut slot.0,
			position: &mut position.0,
			schedule: &mut schedule.0,
			leaving: &mut leaving.0,
		};
		let env = ScriptEnv {
			options: &options,
			accounts: &mut accounts,
			content: content.source(),
		};
		let mut talk = Talk {
			client: packet.client,
			standing,
			env,
			replies: &mut replies,
			events: &mut events,
		};
		talk.handle_packet(clock.now(), packet.type_id, &packet.body, &packet.packet);
	}
	for event in events {
		log.record(event);
	}
	Replies(replies)
}
