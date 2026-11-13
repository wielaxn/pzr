//! Movement stage: the step against the squares, sliding along what blocks it (PK1 to PK5, PK16).

use pz_actors::LocalPlayer;
use pz_actors::placement::Position;
use pz_collision::{
	Axis, Collided, StepOutcome, TerrainCollision, keep_clear_of_walls, resolve_step,
};
use pz_entities::hecs::Entity;
use pz_entities::{In, Out, Query, Res, Time};
use pz_world::Terrain;

use crate::ecs::handoffs::{StepOutcomes, WantedSteps};
use crate::ecs::resources::wall_clearance::WallClearance;

/// Which axis is tried first when both are blocked: it alternates update by update (PK1).
fn favoured_axis(tick: u64) -> Axis {
	if tick.is_multiple_of(2) {
		Axis::Across
	} else {
		Axis::Down
	}
}

/// A player in a world is stopped by its squares; without a world (the net client, a bare test) the step is taken whole.
pub fn player_collision(
	steps: In<WantedSteps>,
	time: Res<Time>,
	terrain: Option<Res<Terrain>>,
	clearance: Res<WallClearance>,
	mut outcomes: Out<StepOutcomes>,
	mut players: Query<(Entity, &mut Position, &mut Collided, &LocalPlayer)>,
) {
	let favoured = favoured_axis(time.ticks());
	for (entity, position, collided, _) in players.iter() {
		let wanted =
			steps.0.iter().find(|(asked, _)| *asked == entity).map(|(_, wanted)| wanted.step);
		let old = (position.x, position.y);
		let standing = StepOutcome {
			position: old,
			collided: Default::default(),
			blocker: None,
		};
		let outcome = match (wanted, terrain.as_ref()) {
			(None, None) => standing,
			(Some(step), None) => StepOutcome {
				position: (old.0 + step.0, old.1 + step.1),
				..standing
			},
			(step, Some(terrain)) => {
				let world = terrain.view();
				let view = TerrainCollision::new(&*world, position.level);
				let mut outcome = match step {
					Some(step) => resolve_step(&view, old, step, favoured),
					None => standing,
				};
				// pzr:ext Q302 the player is kept a set distance from the line of a wall, a window or a shut door while it moves, the drift after the keys are released included, by at most a few hundredths of a tile an update so that it eases off instead of jumping; nothing in the faithful profile
				outcome.position = eased_off_walls(
					outcome.position,
					keep_clear_of_walls(&view, outcome.position, clearance.0),
				);
				outcome
			}
		};
		position.x = outcome.position.0;
		position.y = outcome.position.1;
		*collided = Collided {
			sides: outcome.collided,
			blocker: outcome.blocker,
		};
		outcomes.0.push((entity, outcome));
	}
}

/// The most the clearance moves the player in one update: about a run step. A bigger push (the player entered a square beside a wall and
/// stood inside its band) is spread over a few updates, so the body never jumps by a third of a tile.
const MOST_PUSH_PER_UPDATE: f64 = 0.05;

/// `kept` is where the clearance wants the player; the player goes there, or as far along the way as one update allows.
fn eased_off_walls(
	position: (f64, f64),
	kept: (f64, f64),
) -> (f64, f64) {
	let (east, south) = (kept.0 - position.0, kept.1 - position.1);
	let push = east.hypot(south);
	if push <= MOST_PUSH_PER_UPDATE {
		return kept;
	}
	let share = MOST_PUSH_PER_UPDATE / push;
	(position.0 + east * share, position.1 + south * share)
}
