//! Movement stage: the step the speed of the gait makes along the body angle, or, while aiming, the strafe clips' step (PL-M1, PL-M2,
//! PL-A2, AIM-M1; client-rates G2, G4).

use pz_actors::LocalPlayer;
use pz_actors::logic::movement::Movement;
use pz_entities::hecs::Entity;
use pz_entities::{In, Out, Query, Res, Time};

use crate::ecs::components::{
	AdjustedVariables, BodyTurn, ClipSpeed, ClipTurnTravel, Locomotion, StrafeVariables, TurnTravel,
};
use crate::ecs::handoffs::{Aims, Gaits, MoveIntents, WantedStep, WantedSteps};
use crate::ecs::resources::player_speed_source::PlayerSpeedSource;
use crate::ecs::resources::strafe_by_clips::StrafeByClips;
use crate::logic::speed::{SpeedInputs, steady_speed};
use crate::logic::strafe::strafe_ground_speed;
use crate::logic::strafe_ramp::{HeldKeys, StrafeRamp};

type StepParts<'a> = (
	Entity,
	&'a mut Locomotion,
	&'a BodyTurn,
	&'a AdjustedVariables,
	&'a Movement,
	Option<&'a ClipSpeed>,
	Option<&'a ClipTurnTravel>,
	Option<&'a StrafeVariables>,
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
	for (entity, locomotion, body, variables, movement, clip_speed, turn_travel, strafe, _) in
		players.iter()
	{
		let angle = body.0.angle;
		let aiming = aims.of(entity).is_some();
		// pzr:dev D111 an aiming player in an app without the animation plugin moves by the speeds measured at each angle to the facing, not by the travel of the clips
		let clip_travel = clip_speed
			.and_then(|clip| clip.0)
			.filter(|_| *source == PlayerSpeedSource::ClipTravel)
			.filter(|_| !aiming || by_clips.0);
		let wanted = if let Some(travel) = clip_travel {
			clip_step(travel, turn_travel.and_then(|part| part.0), angle, seconds)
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

/// The clips move the player along the body angle, forwards and to the side (animation-clips AC16).
/// The part of a turn-around clip that runs on its own line (`ClipTurnTravel`) is taken out of the sum and goes along that line.
fn clip_step(
	travel: (f64, f64),
	turn_part: Option<TurnTravel>,
	angle: f64,
	seconds: f64,
) -> Option<WantedStep> {
	let mut velocity = in_the_world(travel, angle);
	if let Some(part) = turn_part {
		let on_the_body = in_the_world(part.speed, angle);
		let on_the_line = in_the_world(part.speed, part.heading);
		velocity.0 += on_the_line.0 - on_the_body.0;
		velocity.1 += on_the_line.1 - on_the_body.1;
	}
	let speed = velocity.0.hypot(velocity.1);
	(speed > 0.0).then_some(WantedStep {
		step: (velocity.0 * seconds, velocity.1 * seconds),
		speed,
	})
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
