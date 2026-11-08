//! Zombies stage: records what each zombie is doing as its turn begins, so that the rules that follow act on the zombie once each.

use pz_entities::hecs::Entity;
use pz_entities::{Out, Query};

use crate::ecs::handoffs::{Action, Actions};
use crate::logic::fight::state::Fight;
use crate::logic::mind::{Mind, Phase};

/// Lists the zombies that are doing something, in entity order, with their phase and whether they follow a route.
pub fn choose_actions(
	mut zombies: Query<(Entity, &Mind, Option<&Fight>)>,
	mut actions: Out<Actions>,
) {
	for (entity, mind, fight) in zombies.iter() {
		// pzr:opt D003 idle zombies are skipped when the turn's actions are listed, since nothing could change their state (zombie_population, zombie_senses)
		if mind.phase == Phase::Idle {
			continue;
		}
		// A zombie in a state of the fight (lunging, attacking, staggering, down, eating, dead) is moved by the fight, not the chase.
		if fight.is_some_and(Fight::holds_zombie) {
			continue;
		}
		let follows_route = match mind.phase {
			Phase::Walking => mind.route.is_some(),
			phase => matches!(phase, Phase::Crossing(_)),
		};
		actions.0.push((
			entity,
			Action {
				phase: mind.phase,
				follows_route,
			},
		));
	}
}
