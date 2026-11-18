//! What a host asks the renderer for: one picture of a shot, as one of six kinds.

use std::sync::Arc;

use pz_world::{ObjectHighlight, ObjectSwing};

use crate::floor_items::FloorItem;
use crate::frame::{DepthReferences, PictureMap, WorldRect};
use crate::projection::Camera;
use crate::scene::Shot;
use crate::types::canvas::ExactPicture;
use crate::world::{OpenDoors, SightSource};

/// What is made of the picture.
pub enum PictureKind {
	/// A frame with an atlas of its own (the harness path: one frame, one atlas).
	Frame,
	/// Only the cut-away plan of the picture: which walls are cut, which buildings are collapsed and what each square can see.
	Plan,
	/// Only the map of the picture's sprites: what a picture of this camera would hold.
	Map,
	/// A frame whose sprites go in the atlas that lasts, with the map of its sprites. `references` replace the frame's own northmost row
	/// when a canvas that exists already is to be matched.
	Canvas {
		references: Option<DepthReferences>,
		/// A canvas larger than the window is made only when its sprites in the window are those of the exact picture.
		must_match: Option<Arc<ExactPicture>>,
	},
	/// How a canvas whose sprites are `previous` becomes this picture: which part changed and the sprites that meet it.
	Change {
		previous: Arc<PictureMap>,
		/// The canvas is drawn again in part only when it then agrees with the exact picture of the window.
		must_match: Option<Arc<ExactPicture>>,
	},
	/// Whether the held canvas still holds exactly the sprites of the picture of this camera in `window`; the camera is the window's.
	Scene {
		window: WorldRect,
	},
}

impl PictureKind {
	/// The window the picture is for, when it is made over a larger rectangle than the window's: a canvas that must match the exact picture of the
	/// window, or the change of one. What depends on the window (the trees the stock leaves undrawn outside it, and so the trees whose fade is stepped)
	/// is worked out for that window and not for the canvas, so a canvas and the exact picture of the window it is shown through agree.
	pub fn window_of_a_larger_picture(&self) -> Option<&WorldRect> {
		match self {
			PictureKind::Canvas {
				must_match: Some(exact),
				..
			}
			| PictureKind::Change {
				must_match: Some(exact),
				..
			} => Some(&exact.window),
			_ => None,
		}
	}
}

/// The squares a recorded game listed as seen, over the area it listed: a harness that compares with that game starts the memory from them.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct SeenList {
	/// Every listed square (`seen` or not).
	pub listed: std::collections::HashSet<(i32, i32, i32)>,
	/// The listed squares the game had seen.
	pub seen: std::collections::HashSet<(i32, i32, i32)>,
}

/// What the player has seen before the picture is made.
#[derive(Debug, Clone)]
pub enum SeenBefore {
	/// The squares the renderer's earlier pictures marked seen: a client that plays a game.
	Remembered,
	/// Nothing: the picture is of a world nobody has looked at (the harness, whose stock pictures were taken in fresh worlds).
	Nothing,
	/// What a recorded game's listing says, and nothing else: its listed squares are seen or not as it says, so the picture's light has the same
	/// memory as the recorded one whatever the game did before the picture (the stock's seen flags are not a function of the picture's own scene).
	Listed(Arc<SeenList>),
}

impl SeenBefore {
	/// Whether the picture starts from an empty memory (and then adds what its scene looks at).
	pub fn is_nothing(&self) -> bool {
		matches!(self, SeenBefore::Nothing)
	}

	/// Whether the memory is the one earlier pictures made.
	pub fn is_remembered(&self) -> bool {
		matches!(self, SeenBefore::Remembered)
	}
}

/// One picture to make.
pub struct PictureRequest {
	pub shot: Shot,
	/// The camera of the window (or of the rectangle of the world) the picture is for.
	pub camera: Camera,
	pub kind: PictureKind,
	/// Whether the cut-away facts and plain lists of squares are kept from picture to picture. A picture with doors drawn open does not
	/// keep them: the facts of a square depend on the doors.
	pub keeps_squares: bool,
	pub open_doors: Option<OpenDoors>,
	/// The items lying on the squares of the game being played (a scene file's own items are in the shot).
	pub floor_items: Arc<Vec<FloorItem>>,
	/// The doors and gates of the game being played that are in the middle of their swing, which its pictures draw from their models.
	pub object_swings: Arc<Vec<ObjectSwing>>,
	/// The objects of the game being played that scripts hold highlighted: the pictures tint each with its highlight colour.
	pub object_highlights: Arc<Vec<ObjectHighlight>>,
	/// Where the player's sight comes from.
	pub sight: Arc<dyn SightSource + Send + Sync>,
	/// What the player has seen already.
	pub seen_before: SeenBefore,
}
