//! Net stage: the animation events of the update reach the timed action of the local player that runs (spec timed-actions TA13).

use pz_actors::{ActionEvents, LocalPlayer};
use pz_entities::Resources;
use pz_entities::hecs::{Entity, World};

use crate::ecs::lua_thread::{lend_world, with_link};

/// Hands each event of the update's nodes that belongs to the local player to the head action's `animEvent`, in the order the nodes fired them.
/// The list stays as it is: the animation plugin replaces it in the next update.
pub fn deliver_action_events(
	world: &mut World,
	resources: &Resources,
) {
	let player = world.query::<(Entity, &LocalPlayer)>().iter().next().map(|(entity, _)| entity);
	let Some(player) = player else {
		return;
	};
	let events: Vec<_> = match resources.read::<ActionEvents>() {
		Some(kept) => kept.0.iter().filter(|event| event.character == player).cloned().collect(),
		None => return,
	};
	if events.is_empty() {
		return;
	}
	lend_world(world, resources, || {
		with_link(|link| {
			for event in &events {
				link.deliver_action_event(player, &event.name, &event.parameter);
			}
		});
	});
}
