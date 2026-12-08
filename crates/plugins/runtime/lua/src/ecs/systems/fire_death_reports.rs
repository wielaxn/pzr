//! Net stage: what the bodies lost and the deaths of this update become the Lua events, and a dead character that lies on the floor has its body
//! made (spec player-danger DG11, DG14; player-death PE3 to PE7).

use pz_actors::body_health::body_state::BodyHealth;
use pz_actors::{DamageEvents, DeathReport, DeathReports};
use pz_entities::Resources;
use pz_entities::hecs::{Entity, World};

use crate::ecs::lua_thread::{lend_world, with_link};
use crate::ecs::resources::lua_events::LuaEventErrors;

/// Fires `OnPlayerGetDamage` for each loss, `OnCharacterDeath`, the hand drop and `OnPlayerDeath` for each kill, and runs the death call (the body and
/// `OnDeadBodySpawn`) of each character whose body is due, in this order.
pub fn fire_death_reports(
	world: &mut World,
	resources: &Resources,
) {
	let losses =
		resources.write::<DamageEvents>().map(|mut losses| losses.take_all()).unwrap_or_default();
	let reports =
		resources.write::<DeathReports>().map(|mut reports| reports.take_all()).unwrap_or_default();
	let due: Vec<Entity> = world
		.query::<(Entity, &BodyHealth)>()
		.iter()
		.filter(|(_, body)| body.death.body_is_due())
		.map(|(entity, _)| entity)
		.collect();
	if losses.is_empty() && reports.is_empty() && due.is_empty() {
		return;
	}
	let Some(mut errors) = resources.write::<LuaEventErrors>() else {
		return;
	};
	lend_world(world, resources, || {
		with_link(|link| {
			for (character, loss) in losses {
				link.fire_damage(character, loss, &mut errors);
			}
			for report in reports {
				let DeathReport::Killed {
					character,
					..
				} = report;
				link.fire_killed(character, &mut errors);
			}
			for character in due {
				link.run_death_call(character, &mut errors);
			}
		});
	});
}
