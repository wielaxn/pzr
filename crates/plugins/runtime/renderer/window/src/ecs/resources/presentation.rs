//! Where the presentation of pictures stands: what is on the screen, what the window needs, and whether the run is over.

use std::time::Instant;

use pz_render_shared::aim_marker::MarkerDraw;

use crate::scene_state::ComposedFrom;

/// What the presentation systems keep from pass to pass, and tell the loop.
#[derive(Default)]
pub struct Presentation {
	/// What the picture to show was made from last.
	pub composed: Option<ComposedFrom>,
	/// Where the camera looked for the picture on the screen (the camera of the request the scene thread answered), for the frame trace.
	pub picture_camera: Option<pz_render_shared::projection::FollowedPosition>,
	/// The aim marker planned for this pass, laid over the picture after the final pass.
	pub marker: Vec<MarkerDraw>,
	/// A picture was put on the window in this pass.
	pub presented: bool,
	/// The window must be given a picture again (a new one, or the window was uncovered).
	pub needs_showing: bool,
	/// The window was uncovered during this pass.
	pub exposed: bool,
	/// The player closed the window or asked to quit.
	pub quit_requested: bool,
	/// A new picture was composed in this pass.
	pub drew: bool,
	/// The run ends after this pass, once the screen shows the last picture.
	pub exit_now: bool,
	/// When the run first wanted to end with the scene thread not yet settled.
	pub exit_wait_started: Option<Instant>,
	/// Why the run cannot go on.
	pub failure: Option<String>,
}
