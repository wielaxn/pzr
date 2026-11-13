//! World stage: the damage asked of doors and windows is taken from their health, and an object whose health is gone breaks (spec
//! `sim/doors-windows.md` D7, W4).

use pz_entities::{Res, ResMut, Resources};

use crate::ecs::resources::object_health::{
	DOOR_HEALTH, DamageTarget, ObjectDamage, ObjectDamageRequests, ObjectHealth, WALL_PIECE_HEALTH,
	WINDOW_HEALTH,
};
use crate::ecs::resources::state_requests::{StateRequest, StateRequests};
use crate::ecs::resources::terrain::Terrain;
use crate::logic::edit::{WorldCommands, WorldEdit};
use crate::logic::object_state::StateChange;
use crate::logic::objects::ObjectKind;

/// Takes each damage from the object it names, in the order asked. Damage for a barricade goes to the barricade across the door or
/// window and not to the object (F4); damage for a wall piece is counted in its health and breaks nothing. A window whose health reaches 0 is asked to smash its glass (it keeps
/// its health and takes no more damage); a door whose health reaches 0 is removed from its square. Damage to anything else, to an
/// object that is not there, or to a window that is already broken changes nothing. Both changes reach the terrain at the boundary
/// step of this stage.
pub fn apply_object_damage(
	mut damage: ResMut<ObjectDamageRequests>,
	terrain: Res<Terrain>,
	mut health: ResMut<ObjectHealth>,
	mut requests: ResMut<StateRequests>,
	mut commands: ResMut<WorldCommands>,
) {
	for hurt in damage.0.drain(..) {
		let place = (hurt.pos, hurt.index);
		let Some(kind) = kind_of(&terrain, hurt) else {
			continue;
		};
		if hurt.target == DamageTarget::Barricade {
			requests.0.push(StateRequest {
				pos: hurt.pos,
				index: hurt.index,
				change: StateChange::HurtBarricade {
					amount: hurt.amount,
				},
			});
			continue;
		}
		if hurt.target == DamageTarget::WallPiece {
			// pzr:dev D042 a wall piece keeps its health and nothing happens when the health is gone: no break was measured
			health.take_eighths(place, hurt.amount, WALL_PIECE_HEALTH);
			continue;
		}
		if health.left(place).is_some_and(|left| left <= 0) {
			continue;
		}
		match kind {
			ObjectKind::Window if health.take(place, hurt.amount, WINDOW_HEALTH) <= 0 => {
				requests.0.push(StateRequest {
					pos: hurt.pos,
					index: hurt.index,
					change: StateChange::SmashGlass,
				});
			}
			ObjectKind::Door if health.take(place, hurt.amount, DOOR_HEALTH) <= 0 => {
				commands.record(WorldEdit::RemoveObject {
					pos: hurt.pos,
					index: hurt.index,
				});
				health.forget(place);
			}
			ObjectKind::Window | ObjectKind::Door => {}
			_ => {}
		}
	}
}

fn kind_of(
	terrain: &Terrain,
	hurt: ObjectDamage,
) -> Option<ObjectKind> {
	let view = terrain.view();
	let square = view.square(hurt.pos)?;
	Some(square.object(hurt.index)?.kind())
}

/// The system runs only when damage is waiting.
pub fn damage_is_waiting(resources: &Resources) -> bool {
	resources.read::<ObjectDamageRequests>().is_some_and(|damage| !damage.0.is_empty())
}
