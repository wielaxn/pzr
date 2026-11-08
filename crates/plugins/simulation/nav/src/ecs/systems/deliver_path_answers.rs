//! Nav stage: hands back the route answers that are due this tick (spec navigation N2 and N15).

use pz_entities::hecs::Entity;
use pz_entities::{Query, Res, ResMut, Time};

use crate::ecs::resources::path_service::PathService;

/// Delivers the answers due in this tick to their askers' side of the service. An answer for a character that is gone is dropped.
pub fn deliver_path_answers(
	mut service: ResMut<PathService>,
	time: Res<Time>,
	mut characters: Query<Entity>,
) {
	let view = characters.view();
	service.deliver_due(time.ticks(), |character| view.contains(character));
}
