//! What a host asks the renderer for: one picture of a shot, as one of six kinds.

use std::sync::Arc;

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
	/// Where the player's sight comes from.
	pub sight: Arc<dyn SightSource + Send + Sync>,
}
