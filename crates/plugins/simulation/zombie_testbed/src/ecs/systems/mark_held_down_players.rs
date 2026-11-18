//! Vision stage: a player knocked down, getting up or lying on the floor is marked as held down, so the zombies that walk up to it do not attack it.

use pz_actors::PlayerKind;
use pz_entities::Resources;
use pz_entities::hecs::{Entity, With, World as Entities};
use pz_player::Locomotion;
use pz_zombies::HeldDown;

/// Puts the marker on each player whose state keeps it on the floor and takes it off the others (ZC-RUN-1: a living player held down is not attacked).
/// The state is the one the animation plugin sets in the traversal states (`Locomotion::lying_down`).
// pzr:ext D1534 a player on the floor (knocked down, getting up, lying) is not attacked and not eaten while alive; the original's zombie walks up and does nothing (16 of 16 trials), and eating a living player was not seen
pub fn mark_held_down_players(
	entities: &mut Entities,
	_resources: &Resources,
) {
	let lying: Vec<(Entity, bool)> = entities
		.query::<With<(Entity, &Locomotion), &PlayerKind>>()
		.iter()
		.map(|(handle, locomotion)| (handle, locomotion.lying_down))
		.collect();
	for (player, lying_down) in lying {
		let marked = entities.satisfies::<&HeldDown>(player);
		match (lying_down, marked) {
			(true, false) => {
				let _ = entities.insert_one(player, HeldDown);
			}
			(false, true) => {
				let _ = entities.remove_one::<HeldDown>(player);
			}
			_ => {}
		}
	}
}
