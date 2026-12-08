//! Net stage: what the player's attack state reported this update becomes the Lua events of the attack (spec player-combat PA16, PA25; weapon-melee WM4).

use pz_actors::AttackReports;
use pz_entities::Resources;
use pz_entities::hecs::World;

use crate::ecs::lua_thread::{lend_world, with_link};
use crate::ecs::resources::lua_events::LuaEventErrors;

/// Fires `OnWeaponSwing` (after stopping the queued actions) for a press the animation accepted, `OnWeaponSwingHitPoint` for the swing's collision
/// moment and `OnPlayerAttackFinished` for an attack that connected, in the order they were reported. The list stays as it is: the animation plugin
/// empties it at the start of the next update.
pub fn fire_attack_reports(
	world: &mut World,
	resources: &Resources,
) {
	let reports: Vec<_> = match resources.read::<AttackReports>() {
		Some(kept) => kept.0.clone(),
		None => return,
	};
	if reports.is_empty() {
		return;
	}
	let Some(mut errors) = resources.write::<LuaEventErrors>() else {
		return;
	};
	lend_world(world, resources, || {
		with_link(|link| {
			for report in reports {
				link.fire_attack_report(report, &mut errors);
			}
		});
	});
}
