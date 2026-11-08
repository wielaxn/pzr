//! Zombies stage: each zombie takes up the answer to its request for a route (navigation N20, N22).

use pz_entities::{In, Query};

use crate::ecs::handoffs::RouteAnswers;
use crate::logic::answers::receive_answer;
use crate::logic::mind::Mind;

/// A found route becomes the zombie's route; no route or "already there" ends or changes its walk.
pub fn receive_route_answers(
	answers: In<RouteAnswers>,
	mut minds: Query<&mut Mind>,
) {
	let mut view = minds.view();
	for (entity, answered) in &answers.0 {
		if let Some(mind) = view.get_mut(*entity) {
			receive_answer(mind, answered.clone());
		}
	}
}
