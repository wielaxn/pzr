//! Movement stage: the step against the squares, sliding along what blocks it (PK1 to PK5, PK16).

use pz_actors::LocalPlayer;
use pz_actors::placement::Position;
use pz_collision::{
	Axis, Collided, StepOutcome, TerrainCollision, fence_block, keep_clear_of_walls, resolve_step,
	slowed_on_stairs, stairs_on, step_level,
};
use pz_entities::hecs::Entity;
use pz_entities::{In, Out, Query, Res, Time};
use pz_world::Terrain;

use crate::ecs::components::Locomotion;
use crate::ecs::handoffs::{FenceBlocks, StepOutcomes, WantedSteps};
use crate::ecs::resources::wall_clearance::WallClearance;
use crate::logic::single_place::stored;

/// Which axis is tried first when both are blocked: it alternates update by update (PK1).
fn favoured_axis(tick: u64) -> Axis {
	if tick.is_multiple_of(2) {
		Axis::Across
	} else {
		Axis::Down
	}
}

/// A player in a world is stopped by its squares; without a world (the net client, a bare test) the step is taken whole. A player that
/// vaults a fence is stopped by nothing (TV5). A step that a low fence stops on one axis alone is handed on as a fence block. A step that ends
/// on a stairs square is slowed (PL-M3).
pub fn player_collision(
	steps: In<WantedSteps>,
	time: Res<Time>,
	terrain: Option<Res<Terrain>>,
	clearance: Res<WallClearance>,
	mut outcomes: Out<StepOutcomes>,
	mut fence_blocks: Out<FenceBlocks>,
	mut players: Query<(Entity, &mut Position, &mut Collided, &Locomotion, &LocalPlayer)>,
) {
	let favoured = favoured_axis(time.ticks());
	for (entity, position, collided, locomotion, _) in players.iter() {
		// PL-M7: the step is a 32-bit number, added to the 32-bit place in single precision (the sum below, rounded to a float when it is stored)
		let wanted = steps
			.0
			.iter()
			.find(|(asked, _)| *asked == entity)
			.map(|(_, wanted)| (stored(wanted.step.0), stored(wanted.step.1)));
		let old = (position.x, position.y);
		let standing = StepOutcome {
			position: old,
			collided: Default::default(),
			blocker: None,
		};
		let outcome = match (wanted, terrain.as_ref()) {
			(step, _) if locomotion.vault.is_some() => taken_whole(standing, step),
			(None, None) => standing,
			(Some(step), None) => taken_whole(standing, Some(step)),
			(step, Some(terrain)) => {
				let world = terrain.view();
				// A step off the top of a stairs is tested where the way out is: on the level above (STAIRS-TOP).
				let level = step.map_or(position.level, |step| {
					step_level(&*world, old, position.level, step)
				});
				let view = TerrainCollision::new(&*world, level);
				let mut outcome = match step {
					Some(step) => resolve_step(&view, old, step, favoured),
					None => standing,
				};
				if let Some(block) = step.and_then(|step| fence_block(&view, old, step)) {
					fence_blocks.0.push((entity, block));
				}
				outcome.position =
					slowed_on_stairs_square(&*world, position.level, old, outcome.position);
				// pzr:ext Q302 the player is kept a set distance from the line of a wall, a window or a shut door while it moves, the drift after the keys are released included, by at most a few hundredths of a tile an update so that it eases off instead of jumping; nothing in the faithful profile
				outcome.position = eased_off_walls(
					outcome.position,
					keep_clear_of_walls(&view, outcome.position, clearance.0),
				);
				outcome
			}
		};
		position.x = stored(outcome.position.0);
		position.y = stored(outcome.position.1);
		*collided = Collided {
			sides: outcome.collided,
			blocker: outcome.blocker,
		};
		outcomes.0.push((entity, outcome));
	}
}

/// PL-M3: after the world check, a step that ends on a stairs square is three quarters of the step: the character is where three quarters of
/// the way from where it was to where the check put it is.
fn slowed_on_stairs_square(
	world: &dyn pz_world::WorldView,
	level: i32,
	old: (f64, f64),
	checked: (f64, f64),
) -> (f64, f64) {
	if stairs_on(world, checked, level).is_none() {
		return checked;
	}
	let slowed = slowed_on_stairs((checked.0 - old.0, checked.1 - old.1));
	(old.0 + slowed.0, old.1 + slowed.1)
}

/// The step added to the position, whatever lies in the way.
fn taken_whole(
	standing: StepOutcome,
	step: Option<(f64, f64)>,
) -> StepOutcome {
	let step = step.unwrap_or((0.0, 0.0));
	StepOutcome {
		position: (standing.position.0 + step.0, standing.position.1 + step.1),
		..standing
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
