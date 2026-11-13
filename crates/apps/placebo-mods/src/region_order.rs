//! The region-order mod: the zombies' route walking, replaced by a version that walks the zombies one chunk after the other (the order
//! that keeps the squares a chunk's zombies read together in the cache) and hands on exactly what the original system hands on: the same
//! handoff types, the moves, requests and sounds in the order of the actions. The state of a run must not change.

use pz_actors::placement::{Facing, Position};
use pz_entities::hecs::Entity;
use pz_entities::{In, Out, Plugin, PluginCtx, Query, Res, ResMut, Time};
use pz_stages::SimStage;
use pz_world::Terrain;
use pz_world::zombie_map::CHUNK_SQUARES;
use pz_zombies::ecs::handoffs::{Action, Actions, FollowOutcome, Move, Players, RouteRequest};
use pz_zombies::ecs::step_env::step_env;
use pz_zombies::ecs::systems::follow_routes::follow_routes;
use pz_zombies::logic::crossing::cross;
use pz_zombies::logic::follow::walk_route;
use pz_zombies::logic::step::StepOut;
use pz_zombies::{Mind, Phase, Sound, ZombieStats, ZombieTunables};

/// What the chunk-order walk did, so that a test can tell a walk that changed the order from one that found it already in order.
#[derive(Debug, Default, PartialEq)]
pub struct RegionWalkReport {
	/// Zombies walked.
	pub walked: u64,
	/// Ticks in which the chunk order was not the order of the actions.
	pub ticks_reordered: u64,
}

/// Replaces the route walking of the zombies with a walk in chunk order.
pub struct RegionOrderPlugin;

impl Plugin for RegionOrderPlugin {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		ctx.resources.insert(RegionWalkReport::default());
		// pzr:ext D029 a mod walks the zombies chunk by chunk and hands on in the order of the actions; the state does not change
		ctx.add_system(SimStage::Zombies, walk_in_chunk_order).replaces(follow_routes);
	}
}

/// What one zombie's walk gave, kept with its place in the list of actions.
struct Walked {
	order: usize,
	moved: Option<Move>,
	asked: Option<RouteRequest>,
	sounds: Vec<Sound>,
}

/// The chunk a position is in.
fn chunk_of(position: &Position) -> (i32, i32) {
	let (x, y, _) = position.square();
	(x.div_euclid(CHUNK_SQUARES), y.div_euclid(CHUNK_SQUARES))
}

/// Walks every zombie that follows a route, chunk by chunk, and hands on the results as the actions are ordered.
// The parameters are the system's declared access, so their number is the scheduler's to limit (eight), not clippy's.
#[allow(clippy::too_many_arguments)]
pub fn walk_in_chunk_order(
	actions: In<Actions>,
	players: In<Players>,
	terrain: Res<Terrain>,
	tunables: Res<ZombieTunables>,
	time: Res<Time>,
	mut zombies: Query<(&Position, &Facing, &ZombieStats, &mut Mind)>,
	mut outcome: Out<FollowOutcome>,
	mut report: ResMut<RegionWalkReport>,
) {
	let world = terrain.view();
	let env = step_env(&time, &tunables, &*world, (&players.0, &[]));
	let mut view = zombies.view();
	let mut walkers: Vec<((i32, i32), usize, Entity, Action)> = Vec::new();
	for (order, (entity, action)) in actions.0.iter().enumerate() {
		if !action.follows_route {
			continue;
		}
		if let Some((position, ..)) = view.get_mut(*entity) {
			walkers.push((chunk_of(position), order, *entity, *action));
		}
	}
	walkers.sort_by_key(|&(chunk, order, ..)| (chunk, order));
	report.walked += walkers.len() as u64;
	report.ticks_reordered += u64::from(walkers.windows(2).any(|pair| pair[0].1 > pair[1].1));
	let mut walked = Vec::with_capacity(walkers.len());
	for (_, order, entity, action) in walkers {
		let Some((position, facing, stats, mind)) = view.get_mut(entity) else {
			continue;
		};
		let (mut here, mut heading) = (*position, *facing);
		let mut out = StepOut::default();
		match action.phase {
			Phase::Crossing(crossing) => cross(&env, &mut here, stats, mind, crossing, &mut out),
			_ => walk_route(&env, &mut here, &mut heading, stats, mind, &mut out),
		}
		let moved = (here != *position || heading != *facing).then_some(Move {
			zombie: entity,
			position: here,
			facing: heading,
		});
		let asked = out.ask.map(|(from, to)| RouteRequest {
			order,
			zombie: entity,
			from,
			to,
		});
		walked.push(Walked {
			order,
			moved,
			asked,
			sounds: out.sounds,
		});
	}
	walked.sort_by_key(|one| one.order);
	for one in walked {
		outcome.moves.extend(one.moved);
		outcome.requests.extend(one.asked);
		outcome.sounds.extend(one.sounds);
	}
}
