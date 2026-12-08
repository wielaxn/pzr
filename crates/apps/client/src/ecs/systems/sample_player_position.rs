//! Net stage (the end of the tick): notes where the local player stands and what the squares around it forbid, for the position log.

use pz_actors::{LocalPlayer, MeleeDelay};
use pz_actors::placement::{Facing, Position};
use pz_animation::{ActionMachine, AnimationVariables, Animator, RootMotion};
use pz_collision::{Collided, TerrainCollision, cell_of};
use pz_entities::{Query, Res, ResMut, Time};
use pz_player::{BodyTurn, ClipSpeed, Locomotion, PlayerKeys, PlayerSpeedSource};
use pz_world::{SquarePos, Terrain};

use crate::ecs::resources::position_samples::PositionSamples;
use crate::logic::position_facts::blocked_moves;
use crate::types::position_sample::{
	AnimationFacts, KeysHeld, LayerFacts, NodeFacts, PositionSample, TrackFacts,
};

type PlayerParts<'a> = (
	&'a Position,
	&'a Collided,
	&'a Facing,
	&'a BodyTurn,
	&'a Locomotion,
	Option<&'a ClipSpeed>,
	Option<&'a ActionMachine>,
	Option<&'a Animator>,
	Option<&'a RootMotion>,
	Option<&'a AnimationVariables>,
	&'a LocalPlayer,
);

fn gait_name(locomotion: &Locomotion) -> Option<&'static str> {
	use pz_player::Gait;
	locomotion.gait.map(|gait| match gait {
		Gait::Walk => "walk",
		Gait::Run => "run",
		Gait::Sprint => "sprint",
	})
}

fn animation_of(
	machine: Option<&ActionMachine>,
	animator: Option<&Animator>,
	source: PlayerSpeedSource,
	clip: Option<&ClipSpeed>,
	root: Option<&RootMotion>,
	variables: Option<&AnimationVariables>,
	melee_delay: f32,
) -> Option<AnimationFacts> {
	let machine = machine?;
	let playing = animator
		.and_then(|animator| animator.layers.first())
		.and_then(|layer| layer.nodes.iter().find(|node| !node.leaving));
	let clips_move_it =
		source == PlayerSpeedSource::ClipTravel && clip.is_some_and(|c| c.0.is_some());
	Some(AnimationFacts {
		state: machine.0.current.clone(),
		children: machine.0.children.clone(),
		melee_delay,
		node: playing.map(|node| node.name.clone()),
		node_speed: playing.map(|node| node.speed),
		speed_source: if clips_move_it {
			"clips"
		} else {
			"fitted"
		},
		layers: animator.map_or_else(Vec::new, layers_of),
		root_motion: root.map(|root| (root.local, root.rotation)),
		variables: variables.map_or_else(Vec::new, noted_variables),
	})
}

/// The variables the player-motion harness compares: the ones the movement nodes' conditions and speeds read (names as the stock's data
/// files spell them).
const NOTED_VARIABLES: [&str; 21] = [
	"isMoving",
	"isRunning",
	"isSprinting",
	"sneaking",
	"isTurning",
	"isTurning90",
	"isTurningAround",
	"Aim",
	"WalkSpeed",
	"RunSpeed",
	"SprintSpeed",
	"WalkInjury",
	"momentumScalar",
	"targetTwist",
	"initiateAttack",
	"AttackAnim",
	"bDoShove",
	"bShoveAiming",
	"AttackType",
	"CriticalHit",
	"CombatSpeed",
];

/// The noted variables that are set, with their values as text.
fn noted_variables(variables: &AnimationVariables) -> Vec<(&'static str, String)> {
	NOTED_VARIABLES
		.into_iter()
		.filter(|name| variables.is_set(name))
		.map(|name| (name, variables.text(name)))
		.collect()
}

/// All layers of the animator with their live nodes and tracks.
fn layers_of(animator: &Animator) -> Vec<LayerFacts> {
	animator
		.layers
		.iter()
		.map(|layer| LayerFacts {
			state: layer.state.clone(),
			nodes: layer
				.nodes
				.iter()
				.map(|node| NodeFacts {
					name: node.name.clone(),
					weight: node.weight(),
					leaving: node.leaving,
					speed: node.speed,
					tracks: node
						.tracks
						.iter()
						.map(|track| TrackFacts {
							clip: track.clip.clone(),
							time: track.time,
							share: track.share,
						})
						.collect(),
				})
				.collect(),
		})
		.collect()
}

/// The speed the step asked for: the clips' when they move the player, else the speed of the gait's curve; `None` standing.
fn wanted_speed(
	locomotion: &Locomotion,
	clip: Option<&ClipSpeed>,
	source: PlayerSpeedSource,
) -> Option<f64> {
	let from_clips = clip
		.filter(|_| source == PlayerSpeedSource::ClipTravel)
		.and_then(|clip| clip.0)
		.map(|(side, forward)| side.hypot(forward));
	from_clips.or(Some(locomotion.motion.speed)).filter(|speed| *speed > 0.0)
}

/// The name of the room a square is in, if it is in one and the world is there to ask.
fn room_name(
	terrain: Option<&Terrain>,
	at: (i32, i32, i32),
) -> Option<String> {
	let view = terrain?.view();
	let room = view.room_at(SquarePos::new(at.0, at.1, at.2))?;
	Some(room.name.clone())
}

/// Notes the local player after the tick: the keys it ran with, the simulated place, how fast it moved, what blocked the step and the
/// moves out of its square that the squares forbid.
pub fn sample_player_position(
	time: Res<Time>,
	terrain: Option<Res<Terrain>>,
	keys: Res<PlayerKeys>,
	melee_delay: Res<MeleeDelay>,
	source: Option<Res<PlayerSpeedSource>>,
	mut samples: ResMut<PositionSamples>,
	mut players: Query<PlayerParts<'_>>,
) {
	let update = time.ticks() + 1;
	let source = source.map_or(PlayerSpeedSource::default(), |source| *source);
	for (
		position,
		collided,
		facing,
		body,
		locomotion,
		clip,
		machine,
		animator,
		root,
		variables,
		_,
	) in players.iter()
	{
		let place = (position.x, position.y);
		let moved =
			samples.previous.map_or(0.0, |before| (place.0 - before.0).hypot(place.1 - before.1));
		samples.previous = Some(place);
		if !samples.notes(update) {
			continue;
		}
		let square = cell_of(place);
		let blocked = terrain.as_ref().map_or_else(Vec::new, |terrain| {
			let world = terrain.view();
			let view = TerrainCollision::new(&*world, position.level);
			blocked_moves(&view, square, place)
		});
		let wanted = wanted_speed(locomotion, clip, source);
		samples.waiting.push(PositionSample {
			update,
			keys: KeysHeld {
				forward: keys.moves.forward,
				left: keys.moves.left,
				backward: keys.moves.backward,
				right: keys.moves.right,
				run: keys.run,
				sprint: keys.sprint,
				sneaking: locomotion.sneaking,
				attack: keys.attack_held,
			},
			gait: gait_name(locomotion),
			place: (position.x, position.y, position.level),
			facing: facing.0,
			body_angle: body.0.angle,
			speed: moved / time.delta(),
			wanted_speed: wanted,
			collided: collided.sides,
			blocker: collided.blocker,
			square,
			blocked,
			room: room_name(terrain.as_deref(), (square.0, square.1, position.level)),
			animation: animation_of(
				machine,
				animator,
				source,
				clip,
				root,
				variables,
				melee_delay.0,
			),
		});
	}
}
