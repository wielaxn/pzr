//! The animation plugin, shared by every animated actor: characters, zombies and animals differ in data (their action group and animation
//! set) and in the variables a small system gives them; the machine, the animator and the events are one implementation (spec
//! `render/animation-state.md`, `render/animation-clips.md`; design `docs/design/animation.md`).
//!
//! - [`logic`]: the pure rules. Conditions (AS6, AS11), one evaluation of the action state machine (AS4, AS5), node selection (AS11), the blend
//!   field (AS16), node speed (AS15), starting, replacing and fading nodes with their transitions (AS13, AS14), track time with the sync
//!   (AS17), event firing (AS19 to AS21), root motion (AC15, AC16), pose mixing (AC9 to AC12, AS18) and the spine twist of a person with its
//!   re-parenting (AC19 to AC20b).
//! - [`types`]: the plain data the rules and the components share, one to a file.
//! - [`ecs`]: [`ActorAnimationPlugin`] (any kind of actor) and [`AnimationPlugin`] (adds the local player's variables and speed), the components of an animated actor, the `AnimationLibrary` and `ClipStore` resources, the handoffs and
//!   the systems of the `Animation` stage, which runs after the movement and behaviour stages and before vision: `player_animation_variables`,
//!   `evaluate_action_states`, `apply_traversal_states`, `set_animator_layers`, `choose_nodes`, `update_nodes`, `advance_tracks`,
//!   `fire_node_events`, `apply_traversal_events`, `hold_flags_while_alive`, `extract_root_motion`, `publish_clip_speed`, `step_twist_angles`, `set_twist_switch`, `set_look_angle`, `mix_poses`.
//! - [`install`]: reading the action groups, animation sets and clips of an install.
//!
//! Built and checked: the locomotion states of the player (idle, movement, run, sprint, turning) against the oracle traces, and the 14
//! traversal states (climbing, vaulting, ladders, ropes, falling, getting up, collide, bumped): their variables, their node choice over
//! every node of the install, their entry and exit on the data, and movement ignored in them (`logic::traversal`). The paths through
//! them (the vault's travel, positions, heights, damage) are not built. The other states of the 98 are read from the data and evaluated
//! by the same machine, but nothing checks them yet. Seams left open are listed in
//! the design document: the turn of root motion by the body angle (measured here, `RootMotion::in_world`), deferred rotation, the
//! hold of the root-motion bone in the pose, random clip choice and start time, and the Lua condition.

pub mod ecs;
pub mod install;
pub mod logic;
pub mod types;

pub use ecs::components::action_machine::ActionMachine;
pub use ecs::components::animation_kind::AnimationKind;
pub use ecs::components::animation_pose::AnimationPose;
pub use ecs::components::animation_variables::AnimationVariables;
pub use ecs::components::animator::Animator;
pub use ecs::components::drawn_pose::DrawnPose;
pub use ecs::components::reported_events::ReportedEvents;
pub use ecs::components::root_motion::RootMotion;
pub use ecs::components::torso_twist::TorsoTwist;
pub use ecs::components::twist_switch::TwistSwitch;
pub use ecs::handoffs::{ActionStateChange, ActionStateChanges, FiredEvents};
pub use ecs::object_swing_plugin::ObjectSwingPlugin;
pub use ecs::plugin::{ActorAnimationPlugin, AnimationPlugin};
pub use ecs::resources::animation_library::AnimationLibrary;
pub use ecs::resources::clip_store::ClipStore;
pub use ecs::resources::idle_blend_variant::IdleBlendVariant;
pub use ecs::resources::kind_animation::KindAnimation;
pub use types::{ActionMachineState, AnimationEvent, VariableValue};

/// The components every animated actor carries.
pub type AnimationBundle = (
	AnimationKind,
	ActionMachine,
	Animator,
	AnimationVariables,
	ReportedEvents,
	AnimationPose,
	RootMotion,
);

/// The components that make an actor a person for the pose (animation-clips AC19, AC20b): the angles of its spine twist and the switch that
/// says whether the twist is applied. Spawn them with the local player's animation bundle; zombies and animals do not carry them, and their
/// pose is the plain mix.
pub type PersonTwistBundle = (TorsoTwist, TwistSwitch);

/// The twist components of a person at rest.
pub fn person_twist() -> PersonTwistBundle {
	(TorsoTwist::default(), TwistSwitch::OFF)
}

/// The animation components of an actor of the kind `kind` (the name of its animation set), starting in the initial state of the kind's
/// action group. `None` when the library does not have the kind. Spawn them with the actor; a local player takes
/// `logic::player_variables::player_defaults()` as its variables.
pub fn animation_bundle(
	library: &AnimationLibrary,
	kind: &str,
	variables: AnimationVariables,
) -> Option<AnimationBundle> {
	let data = library.kind(kind)?;
	Some((
		AnimationKind(kind.to_owned()),
		ActionMachine(ActionMachineState::starting_in(&data.group)),
		Animator::default(),
		variables,
		ReportedEvents::default(),
		AnimationPose::default(),
		RootMotion::default(),
	))
}
