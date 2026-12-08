//! The local player: how the keys move the character (spec `sim/player-locomotion.md`, `sim/player-collision.md`, `sim/player-update.md`).
//!
//! - [`logic`]: the pure rules. Keys to a move direction (PL-I1), the gait (PL-G1 to PL-G4), the speed of a gait from the speed variables
//!   and the start-up curves (client-rates G2, G4, G7), the body angle turning towards the facing (PL-T), the step against the squares
//!   (PK1 to PK5) and the separation of characters (PK10, PK11), the last two by `pz-collision`.
//! - [`ecs`]: [`PlayerPlugin`], the components of a player's movement, the keys as a resource, the handoffs between the systems, and the
//!   systems of the Movement stage, one rule each, in the order of the spec's update: `player_input`, `player_speed_variables`,
//!   `player_gait`, `player_turning`, `player_step`, `player_collision`, `character_separation`; and in the World stage the one that asks
//!   for the squares round the player.
//!
//! Aiming (PL-A, PL-T5): `player_aim` (the aim input of [`PlayerAim`] to the [`Aiming`] flag and the facing the mouse point gives),
//! the strafe variables for the animation ([`StrafeVariables`]) and the strafe speed at each angle to the facing.
//!
//! The height ([`Height`], the `player_height` system): the stairs' height and the level change at their ends (PL-M3, PL-M4), the fall under
//! acceleration and its landing (player-traversal TF1 to TF3).
//!
//! The path follower ([`PathFollowPlugin`]): the walks the Lua gives the player (`getPathFindBehavior2():pathToLocation`) are routed by the path service
//! and walked as if the keys gave the direction, the corners taken at once, a closed door on the route opened, the end reached by the stock's rules (spec
//! player-locomotion PL-P1 to PL-P7).
//!
//! Not here yet (later slices of the player plugin): the state machine (bump falls, window, wall, rope and ladder climbs), the
//! trait and body effects on the move that are not speed variables, the states that end an aim, the tree and bare-feet
//! wounds, and the vehicles.

pub mod ecs;
pub mod logic;
pub mod types;

pub use ecs::components::{
	AdjustedVariables, Aiming, BodyTurn, ClipSpeed, ClipTravelAngle, ClipTurn, FollowStage, GroundUnderfoot,
	Height, Locomotion, PathFollow, Separation, Steer, StrafeVariables,
};
pub use ecs::handoffs::{Aim, Aims, FallReport, FallReports, VaultStart, VaultStarts, WallHits};
pub use ecs::path_follow_plugin::PathFollowPlugin;
pub use ecs::systems::character_separation::character_separation;
pub use ecs::plugin::PlayerPlugin;
pub use ecs::resources::aim_rules::AimRules;
pub use ecs::resources::context_requests::{ContextRequest, ContextRequests};
pub use ecs::resources::hand_requests::{HandDropCause, HandRequest, HandRequests};
pub use ecs::resources::interact_key::InteractKey;
pub use ecs::resources::keys::PlayerKeys;
pub use ecs::resources::player_aim::PlayerAim;
pub use ecs::resources::player_speed_source::PlayerSpeedSource;
pub use ecs::resources::smooth_stop::SmoothStop;
pub use ecs::resources::strafe_by_clips::StrafeByClips;
pub use ecs::resources::wall_clearance::WallClearance;
pub use logic::gait::Gait;
pub use logic::hand_drops::stumble_drops_hands;
pub use logic::window::WindowPanic;
pub use pz_collision::{Collided, CollidedSides, CollisionView, Side};
pub use types::{
	Facing8, Fall, FallSeverity, GaitToggles, Held, HeldKeys, InteractTimer, Landing, LandingClass, PlayerControls, PlayerRules,
	VaultOutcome, VaultTravel, WindowSlide,
};

use logic::turning::BodyAngle;
use pz_actors::CharacterState;
use pz_actors::placement::Facing;

/// The components a local player carries beside a character's own and the position: spawn them with the character. The player faces
/// `facing` (radians, east 0, south a quarter turn) and stands on open ground.
pub type PlayerMovementBundle = (
	Locomotion,
	BodyTurn,
	AdjustedVariables,
	GroundUnderfoot,
	Height,
	Collided,
	Separation,
	Facing,
	ClipSpeed,
	ClipTurn,
	ClipTravelAngle,
	Aiming,
	StrafeVariables,
	CharacterState,
);

/// The movement components of a player at rest facing `facing`.
pub fn player_movement(facing: f64) -> PlayerMovementBundle {
	(
		Locomotion::default(),
		BodyTurn(BodyAngle::facing(facing)),
		AdjustedVariables::default(),
		GroundUnderfoot::default(),
		Height::default(),
		Collided::default(),
		Separation::PLAYER,
		Facing(facing),
		ClipSpeed::default(),
		ClipTurn::default(),
		ClipTravelAngle::default(),
		Aiming::default(),
		StrafeVariables::OFF,
		CharacterState::default(),
	)
}
