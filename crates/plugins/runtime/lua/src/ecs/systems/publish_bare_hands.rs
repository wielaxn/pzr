//! Clock stage: the bare-hands weapon the item scripts describe is handed to the simulation, which shoves and stomps with its reach, cone and push-back (spec
//! player-combat PA3, PA12; weapon-equip WE9). The scripts are the Lua host's: the simulation's own app holds none.

use pz_actors::BareHandsWeapon;
use pz_entities::Resources;
use pz_entities::hecs::World;

use crate::ecs::lua_thread::with_link;

/// Fills the `BareHandsWeapon` resource once the game has a link to the Lua host; later updates leave it as it is.
pub fn publish_bare_hands(
	_world: &mut World,
	resources: &Resources,
) {
	let Some(mut bare_hands) = resources.write::<BareHandsWeapon>() else {
		return;
	};
	if bare_hands.0.is_some() {
		return;
	}
	bare_hands.0 = with_link(|link| link.bare_hands_script()).flatten();
}
