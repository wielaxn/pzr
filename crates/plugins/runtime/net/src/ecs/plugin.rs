//! The net plugin: the vanilla-compatible server side of the network, as one chain of single-purpose systems in the `Net` stage.

use std::sync::Mutex;

use pz_entities::{Plugin, PluginCtx};
use pz_stages::{SimStage, insert_unless_present};

use crate::ecs::resources::chunk_cursor::ChunkCursor;
use crate::ecs::resources::content_source::ContentSource;
use crate::ecs::resources::datagrams::Datagrams;
use crate::ecs::resources::link::RakNetLink;
use crate::ecs::resources::net_clock::{NetClock, WorldStarted};
use crate::ecs::resources::net_events::NetEvents;
use crate::ecs::resources::sessions::Sessions;
use crate::ecs::systems::build_content::build_content;
use crate::ecs::systems::build_periodic::build_periodic;
use crate::ecs::systems::close_sessions::close_sessions;
use crate::ecs::systems::collect_changed_chunks::{a_client_is_connected, collect_changed_chunks};
use crate::ecs::systems::collect_datagrams::collect_datagrams;
use crate::ecs::systems::count_received_packets::count_received_packets;
use crate::ecs::systems::count_sent_packets::count_sent_packets;
use crate::ecs::systems::decode_packets::decode_packets;
use crate::ecs::systems::encode_packets::encode_packets;
use crate::ecs::systems::feed_link::feed_link;
use crate::ecs::systems::handle_client_packets::handle_client_packets;
use crate::ecs::systems::open_sessions::open_sessions;
use crate::ecs::systems::raise_periodic::raise_periodic;
use crate::ecs::systems::read_socket::read_socket;
use crate::ecs::systems::send_packets::send_packets;
use crate::ecs::systems::step_link::step_link;
use crate::ecs::systems::take_link_events::take_link_events;
use crate::ecs::systems::write_socket::write_socket;
use crate::types::account_book::AccountBook;
use crate::types::clock::Millis;
use crate::types::content::ServerContent;
use crate::types::options::ServerOptions;

use crate::ecs::handoffs::{ClientPackets, LinkEvents};

/// Gives an app a vanilla-compatible server: clients connect over the RakNet-compatible link, log in with the original's script and are
/// sent the content's world state (design: `docs/design/ecs.md` section 39).
///
/// This is the vanilla backend only. The owner's own networking plugin is a separate piece of work and is not ported here.
pub struct NetPlugin {
	options: ServerOptions,
	content: Mutex<Option<Box<dyn ServerContent>>>,
	started: Millis,
}

impl NetPlugin {
	/// A server with these options and this content, whose world clock starts at `started` (milliseconds on the host's clock).
	pub fn new(
		options: ServerOptions,
		content: Box<dyn ServerContent>,
		started: Millis,
	) -> Self {
		Self {
			options,
			content: Mutex::new(Some(content)),
			started,
		}
	}
}

impl Plugin for NetPlugin {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		if let Some(content) = self.content.lock().expect("the plugin's content lock").take() {
			ctx.resources.insert(ContentSource(content));
		}
		ctx.resources.insert(RakNetLink::new(&self.options));
		ctx.resources.insert(self.options.clone());
		ctx.resources.insert(WorldStarted(self.started));
		insert_unless_present(ctx, NetClock(self.started));
		insert_unless_present(ctx, AccountBook::default());
		insert_unless_present(ctx, NetEvents::default());
		insert_unless_present(ctx, Sessions::default());
		insert_unless_present(ctx, ChunkCursor::default());
		insert_unless_present(ctx, Datagrams::default());
		register_pump(ctx, SimStage::Net);
	}
}

/// The systems of one pump in the order they run: what came in, who the clients are, what they asked, what is answered, and what goes out.
fn register_pump(
	ctx: &mut PluginCtx<'_>,
	stage: SimStage,
) {
	ctx.add_system(stage, read_socket);
	ctx.add_system(stage, feed_link);
	ctx.add_system(stage, take_link_events);
	// pzr:opt D045 a consumer of an empty handoff does not run; its run on empty input changes nothing (net_pump wire digests, net tests)
	ctx.add_exclusive(stage, open_sessions).takes::<LinkEvents>().skip_if_empty();
	ctx.add_system(stage, collect_changed_chunks).run_if(a_client_is_connected);
	ctx.add_system(stage, decode_packets).skip_if_empty();
	ctx.add_system(stage, count_received_packets).skip_if_empty();
	ctx.add_system(stage, handle_client_packets).skip_if_empty();
	ctx.add_system(stage, raise_periodic);
	ctx.add_system(stage, build_content).skip_if_empty();
	ctx.add_system(stage, build_periodic).skip_if_empty();
	ctx.add_system(stage, encode_packets).skip_if_empty();
	ctx.add_system(stage, count_sent_packets).skip_if_empty();
	ctx.add_system(stage, send_packets).skip_if_empty();
	// pzr:opt D047 sessions are closed only in ticks with link events or client packets, the only things that mark a session as leaving (net_pump, net tests)
	ctx.add_exclusive(stage, close_sessions)
		.takes::<LinkEvents>()
		.takes::<ClientPackets>()
		.skip_if_empty();
	ctx.add_system(stage, step_link);
	ctx.add_system(stage, collect_datagrams);
	ctx.add_system(stage, write_socket);
}
