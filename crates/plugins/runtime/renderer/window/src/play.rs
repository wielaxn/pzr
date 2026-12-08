//! What the frame loop plays beside the window: a game that is told the keys held and the time that passed, once a frame, and says where
//! the camera should look.

use std::time::Duration;

use pz_camera::logic::actions::HeldGaitKeys;
use pz_camera::logic::camera::HeldDirections;
use pz_render_shared::ecs::resources::played_body::PlayedBody;
use pz_render_shared::floor_items::FloorItem;
use pz_render_shared::types::other_body::OtherBody;
use pz_render_shared::world::ObjectSwing;
use pz_render_shared::world::ObjectHighlight;
use pz_render_shared::lighting::LiveClimate;
use pz_render_shared::projection::FollowedPosition;
use pz_render_shared::types::flagged_view::FlaggedView;
use pz_render_shared::weather::LiveWeather;
use pz_render_shared::world::SharedTerrain;

use crate::logic::interpolation::{LastTwoFacings, LastTwoUpdates};

/// What a frame gives the game: the keys held and the real time since the last frame.
#[derive(Debug, Clone, Copy, Default)]
pub struct PlayInput {
	pub held: HeldDirections,
	/// The run and sprint keys held and the sneak key's press of this frame.
	pub gait: HeldGaitKeys,
	pub elapsed: Duration,
	/// The camera as this frame found it (before it follows the place this step gives), for a game that keeps a log of the run.
	pub camera: CameraFacts,
}

/// The camera's numbers of a frame that a game may note: where the picture is centred, the pan, the zoom and the aim input.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CameraFacts {
	/// The place the picture is centred on (east, south).
	pub centre: (f64, f64),
	/// The pan in pixels of the picture.
	pub pan: (i32, i32),
	pub zoom: f32,
	/// The aim input (left control or the right mouse button) is held.
	pub aiming: bool,
	/// While aiming, the world point (east, south) the mouse is over at the height of the player's chest: where the aiming player faces.
	pub aim_point: Option<(f64, f64)>,
	/// The left mouse button is down in this frame (player-combat PA1; weapon-melee PB1: the button is read as a state).
	pub attack_held: bool,
}

/// Where the played character was after the last two updates, and how far into the next update this frame is, so the picture draws it
/// between them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlayedPlace {
	pub places: LastTwoUpdates,
	/// Which way the character faced after the last two updates (radians of the direction `(east, south)`): the forward direction the
	/// cut-away and the field of view read.
	pub facings: LastTwoFacings,
	/// 0 up to 1: the fraction of an update that has passed since the last one.
	pub blend: f64,
	/// The view the character's could-see and can-see flags were last worked out from, when the game has the vision rules: the renewal's place, look and
	/// cone value (`vision-smooth.md` VS1). `None`: the picture works the flags out from the place and facing above.
	pub flagged: Option<FlaggedView>,
}

impl PlayedPlace {
	/// A character whose place is continuous already (it moves by the real time of each frame): nothing to blend.
	pub fn exactly_at(
		at: FollowedPosition,
		facing: f64,
	) -> PlayedPlace {
		PlayedPlace {
			places: LastTwoUpdates::standing_at(at),
			facings: LastTwoFacings::standing_at(facing),
			blend: 0.0,
			flagged: None,
		}
	}

	/// The way the picture of this frame draws the character facing, in radians (the short way round between the last two updates).
	pub fn shown_facing(&self) -> f64 {
		self.facings.blended(self.blend)
	}

	/// The place the picture of this frame draws the character at.
	pub fn shown(&self) -> FollowedPosition {
		self.places.blended(self.blend)
	}
}

/// A game running beside the window.
pub trait Play {
	/// Runs what is owed for this frame. Where the character is, once there is one.
	fn step(
		&mut self,
		input: PlayInput,
	) -> Option<PlayedPlace>;

	/// How the played character's body stands: its pose from the animation, the angle it faces. `None` (the default): the bind pose facing the
	/// view's facing.
	fn played_body(&self) -> Option<PlayedBody> {
		None
	}

	/// Where a script has the pointer, in window pixels (the window pointer, before the camera makes its pair of it), instead of the real
	/// mouse. `None` (the default): the real pointer.
	fn scripted_pointer(&self) -> Option<(f32, f32)> {
		None
	}

	/// Whether the game is paused: no update runs, the camera still moves (spec live-start LS24).
	fn is_paused(&self) -> bool {
		false
	}

	/// The client options changed on an options screen: the game brings what it reads from them (the player's toggles, the sound and window groups)
	/// in step with them.
	fn follow_options(
		&mut self,
		_options: &pz_options::ClientOptionsStore,
	) {
	}

	/// The game's world, which the window draws as the game changes it: the one world of the game, held by its simulation. `None` (the
	/// default): the window builds the install's default world for itself.
	fn scene_world(&self) -> Option<SharedTerrain> {
		None
	}

	/// The climate the game's pictures are lit by: its climate manager's light channels and its clock's hour. `None` (the default): the pictures
	/// are lit as a clear noon.
	fn live_climate(&self) -> Option<LiveClimate> {
		None
	}

	/// The weather the game's pictures draw this frame: its climate manager's channels and the options that change how they are drawn. `None` (the
	/// default): clear weather.
	fn live_weather(&self) -> Option<LiveWeather> {
		None
	}

	/// The items lying on the squares of the game's world, which the pictures draw. `None` (the default): the game has none to show.
	fn floor_items(&self) -> Option<Vec<FloorItem>> {
		None
	}

	/// The objects of the game's world that scripts hold highlighted this frame, which the pictures draw tinted with the highlight colour. It is called once a
	/// frame, before [`Play::floor_items`] (a highlighted floor item is told by the items). `None` (the default): none are highlighted.
	fn object_highlights(&mut self) -> Option<Vec<ObjectHighlight>> {
		None
	}

	/// The doors and gates of the game's world that are in the middle of their swing, which the pictures draw from their models at the time of the
	/// clip. `None` (the default): none swing.
	fn object_swings(&self) -> Option<Vec<ObjectSwing>> {
		None
	}

	/// The bodies of the game's world besides the played character's (zombies, other people), which the pictures draw over the world: where each stands, how it
	/// is dressed and posed. `None` (the default): the game has none to show.
	fn other_bodies(&self) -> Option<Vec<OtherBody>> {
		None
	}

	/// What happened so far, for the report.
	fn summary(&self) -> serde_json::Value;

	/// A line for the frame trace (`--frame-trace`): what the game wants noted for this frame, such as its clock.
	fn trace_note(&self) -> Option<String> {
		None
	}

	/// Leaves the game in order: a session says goodbye, a world is saved.
	fn finish(&mut self) {}
}
