//! Where the world state a vanilla client is sent comes from.

use crate::types::content::ServerContent;

// pzr:dev D034 the net plugin answers a client only from recorded stock-server content; chunk streams and details built from the world do not exist yet
/// The content the builders ask (ecs.md 16.3): the recorded world of the replay stub today, the world plugin's data later.
pub struct ContentSource(pub Box<dyn ServerContent>);

impl ContentSource {
	/// The content to ask.
	pub fn source(&self) -> &dyn ServerContent {
		self.0.as_ref()
	}
}
