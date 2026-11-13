//! Zombies stage: takes the answers to earlier requests for routes that the path service has ready (navigation N2, N15).

use pz_entities::hecs::Entity;
use pz_entities::{Out, Query, Res, ResMut};
use pz_nav::PathService;
use pz_world::Terrain;

use crate::ecs::handoffs::RouteAnswers;
use crate::ecs::zombie_desk::ZombieDesk;
use crate::logic::mind::{Answered, Mind, RouteAnswer};
use crate::logic::route::RouteDesk;

/// For every zombie waiting on a ticket whose answer is due: takes the answer from the service, clears the wait, and hands the answer
/// on.
pub fn collect_route_answers(
	mut service: ResMut<PathService>,
	terrain: Res<Terrain>,
	mut minds: Query<(Entity, &mut Mind)>,
	mut answers: Out<RouteAnswers>,
) {
	let world = terrain.view();
	let mut desk = ZombieDesk {
		service: &mut service,
		world: &*world,
	};
	for (entity, mind) in minds.iter() {
		if let Some(answered) = take_answer(&mut desk, mind) {
			answers.0.push((entity, answered));
		}
	}
}

fn take_answer(
	desk: &mut ZombieDesk<'_>,
	mind: &mut Mind,
) -> Option<Answered> {
	let pending = mind.pending?;
	let answer = desk.take_answer(pending.ticket?)?;
	mind.pending = None;
	Some(Answered {
		answer: RouteAnswer::from_path_answer(&answer, desk),
		renewal: pending.renewal,
		asked_at: pending.asked_at,
	})
}
