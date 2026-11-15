//! What the interact key asks the Lua host to do (spec player-interaction PI1, PI2, world-interaction WI1, WI5).

use pz_entities::hecs::Entity;
use pz_world::SquarePos;

use crate::types::WindowContext;

/// One thing the player's decision asks of the host, which owns the Lua and fires its events.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ContextRequest {
	/// The decision found a door: the engine toggles it with the player's keys, in this update.
	ToggleDoor {
		player: Entity,
		square: SquarePos,
		index: usize,
	},
	/// The decision found a window: the host triggers the contextual action of the context (`OpenWindow`, `CloseWindow`, `ClimbThroughWindow`) on the
	/// player, which the shipped handlers answer by queueing their timed actions.
	Window {
		player: Entity,
		context: WindowContext,
		square: SquarePos,
		index: usize,
	},
	/// The decision found nothing, or was refused: the Lua event `OnContextKey` fires with the player and the held time in milliseconds. A key held down
	/// asks again at every update from the half second.
	ContextKey {
		player: Entity,
		milliseconds: u32,
	},
}

/// The requests of this update, in the order the decisions made them. The host's step takes them out in the same update.
#[derive(Debug, Default)]
pub struct ContextRequests(pub Vec<ContextRequest>);
