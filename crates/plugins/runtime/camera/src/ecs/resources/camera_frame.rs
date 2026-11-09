//! The camera's state of the frame, published for everything that reads the camera: the renderer, the picker, the Lua API
//! (`getCameraOffX/Y`, `IsoCamera.*`, `getCore():getZoom/...`) and the audio parameter.
//!
//! Which Lua functions read which field (the Lua plugin has no client role yet, so nothing binds them today):
//! `getCameraOffX/Y` and `IsoCamera.getOffX/Y/getTOffX/Y` read [`CameraFrame::offsets`] at the draw events and in the interface, and
//! [`CameraFrame::offsets_at_update_events`] at the update events; `IsoCamera.getLastOffX/Y` read [`CameraFrame::previous_offsets`];
//! `IsoCamera.getRightClickOffX/Y` read [`CameraFrame::pan`]; `IsoCamera.getScreen*` read [`CameraFrame::viewport`];
//! `IsoCamera.getOffscreen*` and `getCore():getOffscreenWidth/Height` read [`CameraFrame::offscreen`]; `getCore():getZoom` reads
//! [`CameraFrame::zoom`]; `getNextZoom(p, 0)` reads [`CameraFrame::target_level`]; `getMinZoom/getMaxZoom` the two level fields;
//! `IsoCamera.getCameraCharacterZ` [`CameraFrame::camera_level`].

use pz_render_shared::projection::FollowedPosition;

use crate::logic::view_geometry::Viewport;
use crate::types::camera_mode::CameraMode;

/// The five camera numbers per player (the two offsets, the zoom, the pan and the level) and what follows from them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraFrame {
	pub mode: CameraMode,
	/// The offsets the picture is drawn with: the character's place of this frame plus the pan, cut toward zero (F1, P2).
	pub offsets: (i32, i32),
	/// The offsets as they were before this frame's recentring: the frame before's. A reader at the update events (the tick event of the
	/// scripts) sees these (O2); `IsoCamera.getLastOffX/Y` returns them too (F7).
	pub previous_offsets: (i32, i32),
	/// The pan as the update computed it (P2).
	pub pan: (i32, i32),
	/// The zoom everything uses and `getZoom` reports, the shown level times the scale for a wide window (Z9).
	pub zoom: f32,
	/// The shown level in the list, before the scale.
	pub shown_level: f32,
	/// The level the zoom walks to (`getNextZoom(p, 0)`).
	pub target_level: f32,
	pub min_level: f32,
	pub max_level: f32,
	/// The level the camera looks from (F4), `floor` of it is the player's level for the cut-away walls.
	pub camera_level: f32,
	pub viewport: Viewport,
	/// The off-screen picture size in world units (V3).
	pub offscreen: (i32, i32),
	/// Where the picture is centred, for the renderer: the followed place moved by the pan, at the camera's level.
	pub view_centre: FollowedPosition,
	/// Whether the camera is still moving by itself (a pan away from the centre, a zoom on its way, or a key held on the free camera).
	pub changing: bool,
	/// K12: the sound parameter `CameraZoom`.
	pub audio_zoom: f32,
}

impl CameraFrame {
	/// The offsets a reader at the update events sees (O2): those from before this frame's move.
	pub fn offsets_at_update_events(&self) -> (i32, i32) {
		self.previous_offsets
	}
}

impl Default for CameraFrame {
	fn default() -> CameraFrame {
		CameraFrame {
			mode: CameraMode::FreeViewer,
			offsets: (0, 0),
			previous_offsets: (0, 0),
			pan: (0, 0),
			zoom: 1.0,
			shown_level: 1.0,
			target_level: 1.0,
			min_level: 0.25,
			max_level: 2.5,
			camera_level: 0.0,
			viewport: Viewport {
				left: 0,
				top: 0,
				width: 0,
				height: 0,
			},
			offscreen: (0, 0),
			view_centre: FollowedPosition {
				x: 0.0,
				y: 0.0,
				level: 0.0,
			},
			changing: false,
			audio_zoom: 0.0,
		}
	}
}
