//! R7: some containers name an accept function (a key ring takes keys). The function is shipped Lua, so the engine
//! asks whoever drives the call; this crate only decides when to ask.

use super::item::Item;

/// Answers the accept function a container's script names.
pub trait ItemAcceptor: Send + Sync {
	/// Whether the function called `accept_function` of the container item `container_item` accepts `candidate`.
	fn accepts(
		&self,
		accept_function: &str,
		container_item: &Item,
		candidate: &Item,
	) -> bool;
}

/// An acceptor for callers with no accept functions to run: every candidate passes.
#[derive(Debug, Clone, Copy, Default)]
pub struct AcceptAnything;

impl ItemAcceptor for AcceptAnything {
	fn accepts(
		&self,
		_accept_function: &str,
		_container_item: &Item,
		_candidate: &Item,
	) -> bool {
		true
	}
}
