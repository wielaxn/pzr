//! Zombies stage, before the player's own events: what the interact key decided in the Movement stage (player-interaction PI1, PI2; world-interaction
//! WI1, WI5). A door found is toggled with the player's keys at once and `OnContainerUpdate` fires when it moved; a window found is handed to the Lua as
//! the contextual action of its result (WI3); a key that found nothing fires `OnContextKey(player, milliseconds)`.

use pz_entities::hecs::World;
use pz_entities::Resources;
use pz_lua::Value;
use pz_player::{ContextRequest, ContextRequests};
use pz_world::SquarePos;

use crate::ecs::lua_thread::{fire_now, lend_world, with_link};

const CONTEXT_KEY: &str = "OnContextKey";
const CONTAINER_UPDATE: &str = "OnContainerUpdate";

/// Does the requests of this update in the order the decisions made them. A game with no Lua leaves them (nothing consumes them).
pub fn run_context_requests(
	world: &mut World,
	resources: &Resources,
) {
	if with_link(|_| ()).is_none() {
		return;
	}
	let pending = match resources.write::<ContextRequests>() {
		Some(mut requests) => std::mem::take(&mut requests.0),
		None => return,
	};
	for request in pending {
		match request {
			ContextRequest::ToggleDoor {
				player,
				square,
				index,
			} => toggle_door(world, resources, player, square, index),
			ContextRequest::Window {
				context,
				square,
				index,
				..
			} => trigger_window_action(world, resources, context.action_name(), square, index),
			ContextRequest::ContextKey {
				milliseconds,
				..
			} => fire_context_key(world, resources, milliseconds),
		}
	}
}

fn toggle_door(
	world: &mut World,
	resources: &Resources,
	player: pz_entities::hecs::Entity,
	square: SquarePos,
	index: usize,
) {
	let moved = lend_world(world, resources, || {
		with_link(|link| link.toggle_door(player, square, index)).flatten()
	});
	if moved == Some(true) {
		fire_now(world, resources, CONTAINER_UPDATE, &[]);
	}
}

/// A window the key found: the contextual action runs on the player, which the shipped handlers answer by queueing their timed action. The Lua may
/// change the world (the action's walk, the window), so the world is lent for the call.
fn trigger_window_action(
	world: &mut World,
	resources: &Resources,
	name: &str,
	square: SquarePos,
	index: usize,
) {
	lend_world(world, resources, || {
		with_link(|link| link.trigger_contextual_action(name, square, index))
	});
}

fn fire_context_key(
	world: &mut World,
	resources: &Resources,
	milliseconds: u32,
) {
	let player = with_link(|link| link.player().cloned()).flatten();
	if let Some(player) = player {
		fire_now(world, resources, CONTEXT_KEY, &[player, Value::Number(f64::from(milliseconds))]);
	}
}
