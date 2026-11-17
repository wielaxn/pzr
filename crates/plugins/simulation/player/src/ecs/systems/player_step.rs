//! Movement stage: the step the speed of the gait makes along the body angle, or, while aiming, the strafe clips' step (PL-M1, PL-M2,
//! PL-A2, AIM-M1; client-rates G2, G4).

use pz_actors::LocalPlayer;
use pz_actors::logic::movement::Movement;
use pz_actors::placement::Position;
use pz_collision::Axis;
use pz_entities::hecs::Entity;
use pz_entities::{In, Out, Query, Res, Time};

use crate::ecs::components::{
	AdjustedVariables, BodyTurn, ClipSpeed, ClipTravelAngle, FollowStage, Locomotion, PathFollow,
	StrafeVariables,
};
use crate::ecs::handoffs::{Aims, Gaits, MoveIntents, WantedStep, WantedSteps};
use crate::ecs::resources::player_speed_source::PlayerSpeedSource;
use crate::ecs::resources::strafe_by_clips::StrafeByClips;
use crate::logic::speed::{SpeedInputs, steady_speed};
use crate::logic::strafe::strafe_ground_speed;
use crate::logic::strafe_ramp::{HeldKeys, StrafeRamp};
use crate::logic::window_slide::slide_step;
use crate::types::{VaultTravel, WindowSlide};

type StepParts<'a> = (
	Entity,
	&'a Position,
	&'a mut Locomotion,
	&'a BodyTurn,
	&'a AdjustedVariables,
	&'a Movement,
	Option<&'a ClipSpeed>,
	Option<&'a ClipTravelAngle>,
	Option<&'a StrafeVariables>,
	Option<&'a PathFollow>,
	&'a LocalPlayer,
);

/// The speed is the steady speed of the gait for the variables, climbing along the start-up curve; the step is that speed for the time
/// of the tick, so it does not depend on the update rate. With the clips as the speed source and a speed from the animation plugin, the
/// step is that speed instead (the stock moves the player by the clips it plays: animation-clips AC17). While the player aims the clips move
/// it only when the animation plugin plays the strafe clips ([`StrafeByClips`], which that plugin sets); with no animation plugin it moves
/// along the keys' direction at the speed measured for the angle between the keys and the facing, by the stock's short start and stop.
// The scheduler takes a system's inputs as parameters (up to eight), so the count follows what the one job reads.
#[allow(clippy::too_many_arguments)]
pub fn player_step(
	gaits: In<Gaits>,
	intents: In<MoveIntents>,
	aims: In<Aims>,
	time: Res<Time>,
	source: Res<PlayerSpeedSource>,
	by_clips: Res<StrafeByClips>,
	mut steps: Out<WantedSteps>,
	mut players: Query<StepParts<'_>>,
) {
	let seconds = time.delta();
	for (
		entity,
		position,
		locomotion,
		body,
		variables,
		movement,
		clip_speed,
		travel_angle,
		strafe,
		follow,
		_,
	) in players.iter()
	{
		// PL-P3: a player that stopped at the end of its route is moved the rest of the way by the walk (a creep), not by the clips that wind down
		if follow.is_some_and(|follow| matches!(follow.stage, FollowStage::Settling { .. })) {
			continue;
		}
		// PL-P7: a player that follows a route moves along the route's direction, not the angle its body has turned to so far (measured: the stock's walk takes a corner
		// at once and passes the corner point of the route to within a step)
		let angle = follow
			.and_then(|follow| follow.steer)
			.map_or(body.0.angle, |steer| steer.direction.1.atan2(steer.direction.0));
		if let Some(vault) = locomotion.vault {
			let travel_angle = travel_angle.and_then(|made_at| made_at.0).unwrap_or(angle);
			let vaulted = clip_speed.and_then(|clip| clip.0).and_then(|travel| {
				clip_step(travel, travel_angle, seconds)
					.map(|step| along_the_axis(step, vault.axis()))
			});
			let moved = match vault.window {
				Some(slide) => {
					through_window(vault, &slide, (position.x, position.y), vaulted, seconds)
				}
				None => vaulted,
			};
			steps.0.extend(moved.map(|step| (entity, step)));
			continue;
		}
		if locomotion.movement_ignored {
			let driven = locomotion
				.clip_driven
				.then_some(())
				.and_then(|()| clip_speed?.0)
				.and_then(|travel| {
					let travel_angle = travel_angle.and_then(|made_at| made_at.0).unwrap_or(angle);
					clip_step(travel, travel_angle, seconds)
				});
			steps.0.extend(driven.map(|step| (entity, step)));
			continue;
		}
		let aiming = aims.of(entity).is_some();
		// pzr:dev D111 an aiming player in an app without the animation plugin moves by the speeds measured at each angle to the facing, not by the travel of the clips
		let clip_travel = clip_speed
			.and_then(|clip| clip.0)
			.filter(|_| *source == PlayerSpeedSource::ClipTravel)
			.filter(|_| !aiming || by_clips.0);
		let wanted = if let Some(travel) = clip_travel {
			let travel_angle = if follow.is_some_and(|follow| follow.steer.is_some()) {
				angle
			} else {
				travel_angle.and_then(|made_at| made_at.0).unwrap_or(angle)
			};
			clip_step(travel, travel_angle, seconds)
		} else if aiming {
			let direction = intents
				.0
				.iter()
				.find(|(asked, _)| *asked == entity)
				.and_then(|(_, intent)| intent.direction);
			strafe_step(locomotion, strafe, direction, seconds)
		} else {
			let gait = gaits
				.0
				.iter()
				.find(|(asked, _)| *asked == entity)
				.and_then(|(_, choice)| choice.gait);
			let steady = gait.map(|gait| {
				let inputs = SpeedInputs {
					gait,
					sneaking: locomotion.sneaking,
					walk_variable: f64::from(variables.0.walk),
					run_variable: f64::from(variables.0.run),
					walk_injury: f64::from(movement.variables.walk_injury),
				};
				(gait, steady_speed(&inputs).max(0.0))
			});
			let speed = locomotion.motion.advance(steady, seconds);
			along_the_body(speed, angle, seconds)
		};
		if let Some(step) = wanted {
			steps.0.push((entity, step));
		}
	}
}

/// The clips move the player forwards and to the side in the frame of the body angle of the update they were made in (animation-clips
/// AC16a (3), AC16b: the movement of an update is applied one update later).
fn clip_step(
	travel: (f64, f64),
	angle: f64,
	seconds: f64,
) -> Option<WantedStep> {
	let velocity = in_the_world(travel, angle);
	let speed = velocity.0.hypot(velocity.1);
	(speed > 0.0).then_some(WantedStep {
		step: (velocity.0 * seconds, velocity.1 * seconds),
		speed,
	})
}

/// TV11: a window climb moves the character by its own slide where the slide says so, and by the clips' travel along the axis otherwise.
fn through_window(
	vault: VaultTravel,
	slide: &WindowSlide,
	position: (f64, f64),
	clips: Option<WantedStep>,
	seconds: f64,
) -> Option<WantedStep> {
	let sliding = slide_step(vault.side, slide, position, seconds);
	let clips =
		clips.filter(|_| !sliding.replaces_clip_travel).map_or((0.0, 0.0), |clip| clip.step);
	let step = (sliding.step.0 + clips.0, sliding.step.1 + clips.1);
	let speed = step.0.hypot(step.1) / seconds;
	(speed > 0.0).then_some(WantedStep {
		step,
		speed,
	})
}

/// TV4: of a vault's step only the part along the vault's axis is made; the other coordinate stays.
fn along_the_axis(
	step: WantedStep,
	axis: Axis,
) -> WantedStep {
	let (east, south) = step.step;
	WantedStep {
		step: match axis {
			Axis::Across => (east, 0.0),
			Axis::Down => (0.0, south),
		},
		..step
	}
}

/// A `(side, forward)` vector in the frame of a body turned `angle` radians, in the world's axes.
fn in_the_world(
	(side, forward): (f64, f64),
	angle: f64,
) -> (f64, f64) {
	let (sin, cos) = angle.sin_cos();
	(forward * cos - side * sin, forward * sin + side * cos)
}

/// The fitted speed along the body angle.
fn along_the_body(
	speed: f64,
	angle: f64,
	seconds: f64,
) -> Option<WantedStep> {
	(speed > 0.0).then_some(WantedStep {
		step: (angle.cos() * speed * seconds, angle.sin() * speed * seconds),
		speed,
	})
}

/// AIM-S6, AIM-S8: an aiming player without the clips moves along the direction of its keys at the speed measured for the angle between
/// the keys and the facing, with the stock's short start and stop. A player that was walking when it began to aim keeps moving.
fn strafe_step(
	locomotion: &mut Locomotion,
	strafe: Option<&StrafeVariables>,
	direction: Option<(f64, f64)>,
	seconds: f64,
) -> Option<WantedStep> {
	if locomotion.strafe_ramp.is_still() && locomotion.motion.speed > 0.0 {
		locomotion.strafe_ramp = StrafeRamp::cruising();
	}
	let held = direction.zip(strafe).map(|(direction, strafe)| HeldKeys {
		direction,
		steady: strafe_ground_speed(strafe.delta_x, strafe.delta_y, strafe.speed),
	});
	locomotion.strafe_ramp.advance(held, seconds);
	let speed = locomotion.strafe_ramp.speed();
	locomotion.motion.speed = speed;
	let heading = locomotion.strafe_ramp.heading();
	(speed > 0.0).then_some(WantedStep {
		step: (heading.0 * speed * seconds, heading.1 * speed * seconds),
		speed,
	})
}
