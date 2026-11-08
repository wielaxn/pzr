//! The link to the clients: the RakNet-compatible transport, one connection per client address.

use crate::logic::transport::{ServerTransport, ServerTransportConfig};
use crate::types::options::ServerOptions;

/// Clients the transport holds at once. Our own bound; the stock server's is the `MaxPlayers` option, which the login checks (spec L12),
/// and a few more connections may be in the handshake.
const TRANSPORT_HEADROOM: usize = 16;

/// The link (backend A of ecs.md 16.2): reliable, ordered and split delivery, acknowledgements, resends and timeouts per client.
pub struct RakNetLink(pub ServerTransport);

impl RakNetLink {
	/// A link that answers as `options` says.
	pub fn new(options: &ServerOptions) -> Self {
		Self(ServerTransport::new(ServerTransportConfig {
			address: options.address,
			guid: options.guid,
			settings: options.transport,
			max_connections: options.max_players + TRANSPORT_HEADROOM,
		}))
	}
}
